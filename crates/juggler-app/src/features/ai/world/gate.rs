//! Bot memory v2's write path and its gate (`docs/design/bot-memory-v2.md`
//! §7): every memory Bot keeps from the app's records, the user or
//! dreaming is a [`Candidate`], and [`Writer::write`] is the one way in.
//!
//! 1. **Resolve.** Every role and subject becomes its canonical entity key
//!    through the registry's alias-aware key function
//!    ([`super::pack::entity_key_in`]), so an Account named by one of its
//!    folders lands on the Account once the identity step fills the
//!    aliases. A subject the world doesn't hold yet isn't written: it
//!    [waits](Written::Waiting) (the caller keeps it up to a day).
//! 2. **Gate (code, no model).** A candidate is written only when:
//!    - (a) its subject is a named entity the registry declares;
//!    - (b) it says what happened or holds: a declared event kind with
//!      every role and value its sentence names, a declared predicate
//!      (never a `live` one: the app's records already know it) with its
//!      object, or a declared Note, Commitment or Procedure kind with its
//!      fields;
//!    - (c) it says when;
//!    - (d) it has provenance, from a source its kind declares (a notice
//!      kind, a module, the user, dreaming);
//!    - (e) its qualities are on dimensions its kind declares, each on its
//!      scale: a quality is never written alone, so "went very well" can
//!      only be `outcome = good` on a named event.
//!
//!    Untrusted words (another agent's) are refused: a memory's words are
//!    the app's, the user's, or a checked reflection's.
//! 3. **One node per canonical key.** An event is one node per occurrence
//!    bucket ([`super::pack::event_key`]), and its Pattern one per (event
//!    kind, subject): a repeat adds to `count`, `last`, the distinct days
//!    and the dated evidence ([`super::event`], [`super::pattern`]), never
//!    a node. A functional State's old value is closed and superseded.
//! 4. **Qualities on the event** as properties; the Pattern tallies them.
//!    Entities never carry an outcome (gyrus refuses one on a pointer).
//!
//! [`Writer::finish`] gives the batch, written through the world model's
//! store gate (`MemoryStore::write_world`: the pack, bounds, no secrets,
//! authority) by the caller.

use std::collections::{BTreeMap, HashMap, HashSet};

use gyrus::{Authority, Batch, Label, NewLink, NewNode, Op, Snapshot, Tier};
use jiff::tz::TimeZone;
use juggler_core::storage::memory::world::WorldReader;
use serde_json::{Value, json};

use super::pack::{self, Aliases, Cardinality, Object, Scale, Sort, Source};
use super::{event, pattern};

/// Words a memory holds, typed by whose they are.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Words {
    /// The app's, the user's, or a checked reflection's.
    Trusted(String),
    /// Another agent's: never a memory's words.
    Untrusted(String),
}

impl Words {
    /// Trusted words.
    #[must_use]
    pub fn trusted(text: &str) -> Self {
        Self::Trusted(text.to_owned())
    }
}

/// Where a candidate comes from (§7.1 sources; W3C PROV's
/// `wasDerivedFrom`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Provenance {
    /// A notice of `kind`, row `id` (Needs you, Earlier).
    Notice {
        /// The notice kind.
        kind: String,
        /// Its key (a pull request merged ends `:merged`).
        key: String,
        /// Its row id.
        id: i64,
    },
    /// A module's own record.
    Module {
        /// The module (as the registry's sources name it).
        name: String,
        /// The record's id.
        id: String,
    },
    /// The user, in a Bot turn.
    User {
        /// The turn's id.
        turn: String,
    },
    /// The user's own setting, saved on a screen (a watch, a feed lean, a
    /// report preference; §10a): the user's authority, its evidence the
    /// setting's record and version (`watches:w-1@v2`).
    Setting {
        /// The module that keeps the setting.
        module: String,
        /// Its record and version.
        id: String,
    },
    /// Dreaming's reflection, citing the memories it rests on.
    Model {
        /// The node keys it cites.
        cites: Vec<String>,
    },
}

impl Provenance {
    /// The evidence id a memory keeps for it (`notice:12`, `turn:t-1`).
    #[must_use]
    pub fn evidence(&self) -> String {
        match self {
            Self::Notice { id, .. } => format!("notice:{id}"),
            Self::Module { name, id } => format!("{name}:{id}"),
            Self::User { turn } => format!("turn:{turn}"),
            Self::Setting { module, id } => format!("{module}:{id}"),
            Self::Model { cites } => cites.join(","),
        }
    }

    fn authority(&self) -> Authority {
        match self {
            Self::User { .. } | Self::Setting { .. } => Authority::User,
            Self::Model { .. } => Authority::Model,
            Self::Notice { .. } | Self::Module { .. } => Authority::App,
        }
    }

    fn is_empty(&self) -> bool {
        match self {
            Self::Notice { kind, .. } => kind.trim().is_empty(),
            Self::Module { name, id } => name.trim().is_empty() || id.trim().is_empty(),
            Self::User { turn } => turn.trim().is_empty(),
            Self::Setting { module, id } => module.trim().is_empty() || id.trim().is_empty(),
            Self::Model { cites } => cites.iter().all(|c| c.trim().is_empty()),
        }
    }

    /// The registry source it is.
    fn declared_by(&self, sources: &[Source]) -> bool {
        sources.iter().any(|source| match (source, self) {
            (Source::Notice { kind, key_suffix }, Self::Notice { kind: k, key, .. }) => {
                kind == k && key_suffix.is_none_or(|s| key.ends_with(s))
            }
            (Source::Module(name), Self::Module { name: n, .. }) => name == n,
            (Source::User, Self::User { .. } | Self::Setting { .. })
            | (Source::Model, Self::Model { .. }) => true,
            _ => false,
        })
    }
}

/// An entity named by its kind and an id (a strong id or an alias).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Named {
    /// Its entity kind.
    pub kind: String,
    /// Its id.
    pub id: String,
}

impl Named {
    /// `kind` `id`.
    #[must_use]
    pub fn new(kind: &str, id: &str) -> Self {
        Self {
            kind: kind.to_owned(),
            id: id.to_owned(),
        }
    }

    /// An entity already named by its canonical key (a memory's subject,
    /// as dreaming reads it).
    #[must_use]
    pub fn key(key: &str) -> Self {
        Self {
            kind: String::new(),
            id: key.to_owned(),
        }
    }
}

/// What a candidate says.
#[derive(Clone, Debug, PartialEq)]
pub enum What {
    /// Something happened: a registry event kind, its roles' ids, its
    /// qualities and its other values.
    Event {
        /// The event kind.
        kind: String,
        /// (role name, id) for each role the record names.
        roles: Vec<(String, String)>,
        /// (dimension, value) on the event.
        qualities: Vec<(String, String)>,
        /// (field, words) its sentence names.
        fields: Vec<(String, Words)>,
    },
    /// Something holds: a predicate about a subject.
    State {
        /// The predicate.
        predicate: String,
        /// What it is said of.
        subject: Named,
        /// An entity object.
        object: Option<Named>,
        /// A value object.
        value: Option<Words>,
    },
    /// A Note, Commitment or Procedure: its kind and fields.
    Form {
        /// The form kind.
        form: String,
        /// What it is about.
        subject: Named,
        /// (field, words), in the form's field order.
        fields: Vec<(String, Words)>,
    },
}

/// One memory to write (§7).
#[derive(Clone, Debug, PartialEq)]
pub struct Candidate {
    /// What it says.
    pub what: What,
    /// When it happened or was said, epoch ms.
    pub at_ms: i64,
    /// Where it came from.
    pub provenance: Provenance,
}

/// Why the gate refused a candidate (codes for the upkeep's log).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Refused {
    /// A kind, role, quality, field or predicate the registry doesn't
    /// declare, or a value off its scale.
    Undeclared,
    /// No subject, or not a named entity.
    NoSubject,
    /// A role or value its sentence needs is missing.
    Incomplete,
    /// No time.
    NoWhen,
    /// No provenance, or a source its kind doesn't declare.
    NoProvenance,
    /// Another agent's words.
    Untrusted,
    /// A live predicate: the app's records already know it (§6).
    Live,
}

impl Refused {
    /// The code.
    #[must_use]
    pub const fn code(self) -> &'static str {
        match self {
            Self::Undeclared => "undeclared",
            Self::NoSubject => "no_subject",
            Self::Incomplete => "incomplete",
            Self::NoWhen => "no_when",
            Self::NoProvenance => "no_provenance",
            Self::Untrusted => "untrusted",
            Self::Live => "live",
        }
    }
}

/// What a write did (§7.4).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Written {
    /// A new memory.
    Added(String),
    /// A repeat, counted on the existing memory.
    Counted(String),
    /// A functional State's new value; the old one closed.
    Superseded(String),
    /// Already held (the same evidence again): nothing changed.
    Known(String),
    /// Its subject (or a required role) isn't in the world yet.
    Waiting,
    /// Refused by the gate.
    Refused(Refused),
}

/// What the write path reads of what is stored.
pub trait Stored {
    /// The world holds an entity node with this key.
    fn has(&self, key: &str) -> bool;
    /// A memory node's props as stored.
    fn props(&self, key: &str) -> Option<Value>;
    /// The States about the entity `subject` still current (not closed):
    /// their keys and props.
    fn states_about(&self, subject: &str) -> Vec<(String, Value)>;
}

/// [`Stored`] over the index and SQLite (the app's).
pub struct Live<'a> {
    /// The index now.
    pub snap: &'a Snapshot,
    /// SQLite.
    pub reader: WorldReader<'a>,
}

impl Stored for Live<'_> {
    fn has(&self, key: &str) -> bool {
        self.snap.id_of(key).is_some()
    }

    fn props(&self, key: &str) -> Option<Value> {
        self.snap.id_of(key)?;
        self.reader.node(key).ok().flatten().map(|row| row.props)
    }

    fn states_about(&self, subject: &str) -> Vec<(String, Value)> {
        let kind = Sort::State.node_kind().unwrap_or_default();
        self.reader
            .linked_to(subject, INVOLVES, kind, STATES_READ)
            .unwrap_or_default()
            .into_iter()
            .filter(|row| row.valid_to.is_none())
            .map(|row| (row.key, row.props))
            .collect()
    }
}

/// The States about one subject read when a functional one changes.
const STATES_READ: usize = 200;

/// A node being written: its kind, its props so far and how it is written.
struct Pending {
    node: NewNode,
}

/// The write path for one batch (see the module).
pub struct Writer<'a> {
    stored: &'a dyn Stored,
    aliases: &'a dyn Aliases,
    zone: &'a TimeZone,
    order: Vec<String>,
    nodes: HashMap<String, Pending>,
    links: Vec<NewLink>,
    linked: HashSet<(String, String, String)>,
    ops: Vec<Op>,
    /// Refusals by reason (for the log: numbers only).
    pub refused: BTreeMap<Refused, usize>,
}

impl<'a> Writer<'a> {
    /// A writer over what `stored` holds, keying entities through
    /// `aliases`, on the user's clock `zone`.
    #[must_use]
    pub fn new(stored: &'a dyn Stored, aliases: &'a dyn Aliases, zone: &'a TimeZone) -> Self {
        Self {
            stored,
            aliases,
            zone,
            order: Vec::new(),
            nodes: HashMap::new(),
            links: Vec::new(),
            linked: HashSet::new(),
            ops: Vec::new(),
            refused: BTreeMap::new(),
        }
    }

    /// Nothing written yet.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.nodes.is_empty() && self.links.is_empty() && self.ops.is_empty()
    }

    /// The batch: every node once (its last props), then the links, then
    /// the rest (a pattern's reinforcements, a State's close).
    #[must_use]
    pub fn finish(mut self) -> Batch {
        let mut batch = Batch::new();
        for key in &self.order {
            if let Some(p) = self.nodes.remove(key) {
                batch.node(p.node);
            }
        }
        for link in self.links {
            batch.link(link);
        }
        for op in self.ops {
            batch.op(op);
        }
        batch
    }

    /// Writes `candidate` (see the module).
    pub fn write(&mut self, candidate: &Candidate) -> Written {
        let written = self.gated(candidate);
        if let Written::Refused(why) = written {
            *self.refused.entry(why).or_default() += 1;
        }
        written
    }

    fn gated(&mut self, c: &Candidate) -> Written {
        if c.at_ms <= 0 {
            return Written::Refused(Refused::NoWhen);
        }
        if c.provenance.is_empty() {
            return Written::Refused(Refused::NoProvenance);
        }
        match &c.what {
            What::Event {
                kind,
                roles,
                qualities,
                fields,
            } => self.event(c, kind, roles, qualities, fields),
            What::State {
                predicate,
                subject,
                object,
                value,
            } => self.state(c, predicate, subject, object.as_ref(), value.as_ref()),
            What::Form {
                form,
                subject,
                fields,
            } => self.form(c, form, subject, fields),
        }
    }

    /// The canonical key of an entity, `None` when it names none.
    fn entity(&self, kind: &str, id: &str) -> Option<String> {
        pack::entity_key_in(kind, id, self.aliases)
    }

    /// A named entity's kind and canonical key.
    fn named(&self, n: &Named) -> Option<(&'static str, String)> {
        if n.kind.is_empty() {
            let row = pack::kind_of_key(&n.id).filter(|k| k.sort == Sort::Entity)?;
            return Some((row.name, n.id.clone()));
        }
        let row = pack::entity(&n.kind)?;
        Some((row.name, self.entity(row.name, &n.id)?))
    }

    /// Props as written in this batch, else as stored.
    /// An Event's (and its Pattern's) label: what happened, said by its
    /// kind's sentence with each entity by its stored name (its kind's
    /// word only when it has none, so "which account…" doesn't find every
    /// Account's), never when; the kind's own words when it can't be said.
    fn label_of(&self, props: &Value, kind: &str) -> Label {
        use juggler_core::storage::memory::world_names::NAME_PROP;
        let name_of = |key: &str| {
            let word = pack::kind_of_key(key)?.word;
            let name = self
                .current(key)
                .and_then(|p| p.get(NAME_PROP).and_then(Value::as_str).map(str::to_owned))
                .filter(|n| !n.trim().is_empty());
            Some(name.map_or_else(|| word.to_owned(), |n| super::resolve::quoted(&n)))
        };
        let text = super::outcome_reason::what_words(props, &name_of)
            .unwrap_or_else(|| kind.replace('_', " "));
        Label::Trusted(text)
    }

    fn current(&self, key: &str) -> Option<Value> {
        self.nodes
            .get(key)
            .map(|p| p.node.props.clone())
            .or_else(|| self.stored.props(key))
    }

    fn put(&mut self, node: NewNode) {
        let key = node.key.clone();
        if let Some(p) = self.nodes.get_mut(&key) {
            p.node.props = node.props;
            p.node.as_of = p.node.as_of.max(node.as_of);
            p.node.intensity = p.node.intensity.max(node.intensity);
            if node.valence != 0 {
                p.node.valence = node.valence;
            }
            return;
        }
        self.order.push(key.clone());
        self.nodes.insert(key, Pending { node });
    }

    fn link(&mut self, src: &str, kind: &str, dst: &str, role: Option<&str>, provenance: &str) {
        if !self
            .linked
            .insert((src.to_owned(), kind.to_owned(), dst.to_owned()))
        {
            return;
        }
        let mut link = NewLink::new(src, kind, dst, provenance);
        if let Some(role) = role {
            link.props = json!({ "role": role });
        }
        self.links.push(link);
    }

    #[expect(
        clippy::too_many_lines,
        reason = "the gate's checks in order, then one upsert of the event and its pattern"
    )]
    fn event(
        &mut self,
        c: &Candidate,
        kind: &str,
        roles: &[(String, String)],
        qualities: &[(String, String)],
        fields: &[(String, Words)],
    ) -> Written {
        let Some(ev) = pack::event(kind) else {
            return Written::Refused(Refused::Undeclared);
        };
        if !c.provenance.declared_by(ev.sources) {
            return Written::Refused(Refused::NoProvenance);
        }
        // (b) every role, quality and field declared; (e) each quality on
        // its scale.
        if roles
            .iter()
            .any(|(name, _)| !ev.roles.iter().any(|r| r.name == name))
        {
            return Written::Refused(Refused::Undeclared);
        }
        let mut on: Vec<(String, String)> = Vec::new();
        for (dim, value) in qualities {
            if !ev.qualities.contains(&dim.as_str()) || !on_scale(dim, value) {
                return Written::Refused(Refused::Undeclared);
            }
            on.push((dim.clone(), value.clone()));
        }
        if let Some(default) = ev.outcome
            && ev.qualities.contains(&OUTCOME)
            && !on.iter().any(|(d, _)| d == OUTCOME)
        {
            on.push((OUTCOME.to_owned(), default.to_owned()));
        }
        let mut said: Vec<(String, String)> = Vec::new();
        for (name, words) in fields {
            if !ev.fields.contains(&name.as_str()) {
                return Written::Refused(Refused::Undeclared);
            }
            match words {
                Words::Untrusted(_) => return Written::Refused(Refused::Untrusted),
                Words::Trusted(text) if !text.trim().is_empty() => {
                    said.push((name.clone(), text.trim().to_owned()));
                }
                Words::Trusted(_) => {}
            }
        }
        // (a) the subject, a named entity.
        let id_of = |role: &str| {
            roles
                .iter()
                .find(|(r, id)| r == role && !id.trim().is_empty())
                .map(|(_, id)| id.as_str())
        };
        let Some(subject_role) = ev.roles.iter().find(|r| r.name == ev.subject_role) else {
            return Written::Refused(Refused::Undeclared);
        };
        let Some(subject) =
            id_of(subject_role.name).and_then(|id| self.entity(subject_role.kind, id))
        else {
            return Written::Refused(Refused::NoSubject);
        };
        // Every role resolved to its canonical key; a required one must be
        // held by the world, an optional one is linked only when it is.
        let mut keyed: Vec<(&'static str, String)> = Vec::new();
        for role in ev.roles {
            let key = id_of(role.name).and_then(|id| self.entity(role.kind, id));
            match key {
                Some(key) if self.stored.has(&key) => keyed.push((role.name, key)),
                Some(_) | None if role.required => {
                    return if key.is_none() {
                        Written::Refused(Refused::Incomplete)
                    } else {
                        Written::Waiting
                    };
                }
                _ => {}
            }
        }
        if !keyed.iter().any(|(_, k)| *k == subject) {
            return Written::Waiting;
        }
        // (b) its sentence is whole: every value it names is here.
        let whole = pack::placeholders(ev.sentence).iter().all(|p| {
            *p == SUBJECT
                || keyed.iter().any(|(r, _)| r == p)
                || said.iter().any(|(f, _)| f == p)
                || on.iter().any(|(d, _)| d == p)
        });
        if !whole {
            return Written::Refused(Refused::Incomplete);
        }
        let Some(at) = event::Moment::of(c.at_ms, self.zone) else {
            return Written::Refused(Refused::NoWhen);
        };
        // A kind that splits by values (`split_by`) needs each: what tells
        // one of its subject's doings from another.
        let mut split: Vec<&str> = Vec::new();
        for name in ev.split_by {
            let value = keyed
                .iter()
                .find(|(r, _)| r == name)
                .map(|(_, k)| k.as_str())
                .or_else(|| {
                    said.iter()
                        .find(|(f, _)| f == name)
                        .map(|(_, t)| t.as_str())
                });
            let Some(value) = value else {
                return Written::Refused(Refused::Incomplete);
            };
            split.push(value);
        }
        let (Some(event_key), Some(pattern_key)) = (
            pack::event_key_split(ev.name, &subject, &split, c.at_ms, self.zone),
            pack::pattern_key_split(ev.name, &subject, &split),
        ) else {
            return Written::Refused(Refused::NoSubject);
        };
        let evidence = c.provenance.evidence();
        let Some(bucket) = pack::bucket_key(ev.bucket, c.at_ms, self.zone) else {
            return Written::Refused(Refused::NoWhen);
        };
        let occurrence = event::Occurrence {
            kind: ev.name,
            subject: &subject,
            bucket: &bucket,
            roles: &keyed,
            qualities: &on,
            fields: &said,
            at: &at,
            evidence: &evidence,
            half_life: ev.half_life,
        };
        let before = self.current(&event_key);
        let Some((mut props, change)) = event::occur(before.as_ref(), &occurrence) else {
            return Written::Known(event_key);
        };
        // Its pattern's key, so dreaming's roll-up finds the pattern of a
        // kind that splits by values.
        props[PATTERN] = json!(pattern_key);
        // Bot v3 §3.3 (the five-angle review: Patterns and Events were
        // stored with no label, so phrase search never found them): both
        // are labelled with what happened, its when left out (the
        // Pattern counts the times).
        let label = self.label_of(&props, ev.name);
        let valence = on
            .iter()
            .find(|(d, _)| d == OUTCOME)
            .and_then(|(d, v)| pack::valence(d, v))
            .unwrap_or(0);
        let authority = c.provenance.authority();
        self.put(NewNode {
            props,
            importance: Some(ev.importance),
            intensity: ev.importance,
            valence,
            authority,
            ..NewNode::new(
                Sort::Event.node_kind().unwrap_or_default(),
                &event_key,
                label.clone(),
                c.at_ms,
            )
        });
        let pattern_before = self.current(&pattern_key);
        let pattern_props = pattern::occur(pattern_before.as_ref(), &occurrence);
        self.put(NewNode {
            props: pattern_props,
            importance: Some(ev.importance),
            authority,
            ..NewNode::new(
                Sort::Pattern.node_kind().unwrap_or_default(),
                &pattern_key,
                label,
                c.at_ms,
            )
        });
        let share = subject_role.share;
        self.ops.push(Op::Reinforce {
            key: pattern_key.clone(),
            intensity: (ev.importance * share).clamp(0.0, 1.0),
            valence,
            at: Some(c.at_ms),
        });
        for (role, key) in &keyed {
            self.link(&event_key, INVOLVES, key, Some(role), &evidence);
        }
        self.link(&event_key, INSTANCE_OF, &pattern_key, None, &evidence);
        self.link(
            &pattern_key,
            INVOLVES,
            &subject,
            Some(subject_role.name),
            &evidence,
        );
        match change {
            event::Change::Added => Written::Added(event_key),
            event::Change::Counted => Written::Counted(event_key),
        }
    }

    fn state(
        &mut self,
        c: &Candidate,
        predicate: &str,
        subject: &Named,
        object: Option<&Named>,
        value: Option<&Words>,
    ) -> Written {
        let Some(p) = pack::predicate(predicate) else {
            return Written::Refused(Refused::Undeclared);
        };
        if p.live {
            return Written::Refused(Refused::Live);
        }
        let Some((subject_kind, subject_key)) = self.named(subject) else {
            return Written::Refused(Refused::NoSubject);
        };
        if !p.subjects.contains(&subject_kind) {
            return Written::Refused(Refused::Undeclared);
        }
        let (object_text, object_key) = match (p.object, object, value) {
            (Object::Kinds(kinds), Some(o), None) => {
                let Some((kind, key)) = self.named(o) else {
                    return Written::Refused(Refused::Incomplete);
                };
                if !kinds.contains(&kind) {
                    return Written::Refused(Refused::Undeclared);
                }
                (key.clone(), Some(key))
            }
            (Object::Value, None, Some(Words::Trusted(text))) if !text.trim().is_empty() => {
                (text.trim().to_owned(), None)
            }
            (Object::Value, None, Some(Words::Untrusted(_))) => {
                return Written::Refused(Refused::Untrusted);
            }
            _ => return Written::Refused(Refused::Incomplete),
        };
        if !self.stored.has(&subject_key)
            || object_key.as_deref().is_some_and(|k| !self.stored.has(k))
        {
            return Written::Waiting;
        }
        let Some(key) = pack::state_key(p.name, &subject_key, &object_text) else {
            return Written::Refused(Refused::Incomplete);
        };
        let evidence = c.provenance.evidence();
        let label = match (&object_key, value) {
            (None, Some(Words::Trusted(text))) => Label::Trusted(text.trim().to_owned()),
            _ => Label::none(),
        };
        if let Some(props) = self.current(&key) {
            let mut props = props;
            if !add_evidence(&mut props, &evidence, c.at_ms) {
                return Written::Known(key);
            }
            // A re-say keeps the words its label holds (0.5.10: it was
            // written empty, out of the keyword index), and is current
            // again (a closed State said again holds again).
            let from = props.get("valid_from").and_then(Value::as_i64);
            let mut node = self.restated(&key, props, c, p.importance);
            node.label = label;
            node.valid_from = from.or(Some(c.at_ms));
            self.put(node);
            return Written::Counted(key);
        }
        let mut props = json!({
            "predicate": p.name,
            "subject": subject_key,
            "object": object_text,
            "learned_at": c.at_ms,
            "valid_from": c.at_ms,
        });
        self.on_probation(c, &mut props);
        add_evidence(&mut props, &evidence, c.at_ms);
        let mut node = self.restated(&key, props, c, p.importance);
        node.label = label;
        node.valid_from = Some(c.at_ms);
        self.put(node);
        self.link(&key, INVOLVES, &subject_key, Some(SUBJECT), &evidence);
        if let Some(object_key) = &object_key {
            self.link(&key, INVOLVES, object_key, Some(OBJECT), &evidence);
        }
        self.cite(c, &key);
        // A functional predicate has one current value: the others close.
        let mut superseded = false;
        if p.cardinality == Cardinality::Functional {
            for old in self.current_values(p.name, &subject_key, &key) {
                self.ops.push(Op::Close {
                    key: old.clone(),
                    at: c.at_ms,
                });
                self.link(&key, SUPERSEDES, &old, None, &evidence);
                superseded = true;
            }
        }
        if superseded {
            Written::Superseded(key)
        } else {
            Written::Added(key)
        }
    }

    /// The other current States of `predicate` about `subject`: stored
    /// and open, or written in this batch, and not closed in it.
    fn current_values(&self, predicate: &str, subject: &str, except: &str) -> Vec<String> {
        let closed: HashSet<&str> = self
            .ops
            .iter()
            .filter_map(|op| match op {
                Op::Close { key, .. } => Some(key.as_str()),
                _ => None,
            })
            .collect();
        let says = |props: &Value| {
            props.get("predicate").and_then(Value::as_str) == Some(predicate)
                && props.get("subject").and_then(Value::as_str) == Some(subject)
        };
        let mut out: Vec<String> = self
            .stored
            .states_about(subject)
            .into_iter()
            .filter(|(key, props)| says(props) && key != except)
            .map(|(key, _)| key)
            .collect();
        for key in &self.order {
            if key != except
                && !out.contains(key)
                && self.nodes.get(key).is_some_and(|p| says(&p.node.props))
            {
                out.push(key.clone());
            }
        }
        out.retain(|k| !closed.contains(k.as_str()));
        out
    }

    fn form(
        &mut self,
        c: &Candidate,
        form: &str,
        subject: &Named,
        fields: &[(String, Words)],
    ) -> Written {
        let Some(f) = pack::form(form) else {
            return Written::Refused(Refused::Undeclared);
        };
        let Some((_, subject_key)) = self.named(subject) else {
            return Written::Refused(Refused::NoSubject);
        };
        let mut said: Vec<(&str, String)> = Vec::new();
        for (name, words) in fields {
            let Some(field) = f.fields.iter().find(|x| **x == name) else {
                return Written::Refused(Refused::Undeclared);
            };
            match words {
                Words::Untrusted(_) => return Written::Refused(Refused::Untrusted),
                Words::Trusted(text) if !text.trim().is_empty() => {
                    said.push((field, text.trim().to_owned()));
                }
                Words::Trusted(_) => {}
            }
        }
        let Some(sentence) = pack::render(f.sentence, |p| {
            said.iter().find(|(n, _)| *n == p).map(|(_, t)| t.clone())
        }) else {
            return Written::Refused(Refused::Incomplete);
        };
        if !self.stored.has(&subject_key) {
            return Written::Waiting;
        }
        let mut identity: Vec<&str> = vec![subject_key.as_str()];
        identity.extend(said.iter().map(|(_, t)| t.as_str()));
        let Some(key) = pack::form_key(f.name, &identity) else {
            return Written::Refused(Refused::Incomplete);
        };
        let evidence = c.provenance.evidence();
        if let Some(mut props) = self.current(&key) {
            if !add_evidence(&mut props, &evidence, c.at_ms) {
                return Written::Known(key);
            }
            // A re-say keeps its sentence as its label (0.5.10).
            let mut node = self.restated(&key, props, c, f.importance);
            node.label = Label::Trusted(sentence);
            self.put(node);
            return Written::Counted(key);
        }
        let mut props = json!({ "form": f.name, "subject": subject_key, "said_at": c.at_ms });
        for (name, text) in &said {
            props[*name] = json!(text);
        }
        self.on_probation(c, &mut props);
        add_evidence(&mut props, &evidence, c.at_ms);
        let mut node = self.restated(&key, props, c, f.importance);
        node.label = Label::Trusted(sentence);
        self.put(node);
        self.link(&key, INVOLVES, &subject_key, Some(SUBJECT), &evidence);
        self.cite(c, &key);
        Written::Added(key)
    }

    /// A reflection (§8.4) is on probation: it keeps what it cites and
    /// each cited memory's count then, so dreaming can tell when a later
    /// occurrence agrees.
    fn on_probation(&self, c: &Candidate, props: &mut Value) {
        if let Provenance::Model { cites } = &c.provenance {
            let counts: serde_json::Map<String, Value> = cites
                .iter()
                .map(|k| {
                    let n = self.current(k).map_or(0, |p| event::int(&p, COUNT));
                    (k.clone(), json!(n))
                })
                .collect();
            props["cites"] = json!(cites);
            props["cite_counts"] = Value::Object(counts);
            props["probation"] = json!(true);
        }
    }

    /// A reflection's `derived_from` links to the memories it cites.
    fn cite(&mut self, c: &Candidate, key: &str) {
        if let Provenance::Model { cites } = &c.provenance {
            for cited in cites {
                if self.stored.has(cited) {
                    self.link(key, DERIVED_FROM, cited, None, "dream");
                }
            }
        }
    }

    /// The node of a State or form memory with `props`, as `c`'s source
    /// writes it: a reflection on probation (short, half sure), the
    /// user's at their authority.
    fn restated(&self, key: &str, props: Value, c: &Candidate, importance: f32) -> NewNode {
        let sort = pack::kind_of_key(key).map_or("", |k| k.name);
        let authority = c.provenance.authority();
        let model = authority == Authority::Model;
        let label = self
            .nodes
            .get(key)
            .map_or_else(Label::none, |p| p.node.label.clone());
        NewNode {
            props,
            importance: Some(importance),
            authority,
            confidence: if model { PROBATION_CONFIDENCE } else { 1.0 },
            tier: Tier::Short,
            ..NewNode::new(sort, key, label, c.at_ms)
        }
    }
}

/// How sure a reflection on probation is (dreaming promotes it when a
/// later pattern agrees, §8.4).
pub const PROBATION_CONFIDENCE: f32 = 0.5;

/// A memory's occurrence count prop.
const COUNT: &str = "count";
/// An event's prop naming its pattern's key.
pub const PATTERN: &str = "pattern";
/// The dimension an event's outcome is on.
const OUTCOME: &str = "outcome";
/// A sentence's subject placeholder, and the subject role of a State's
/// or form's link.
const SUBJECT: &str = "subject";
/// A State's object role.
const OBJECT: &str = "object";
/// The link kinds the write path writes (the registry's).
const INVOLVES: &str = "involves";
/// See [`INVOLVES`].
const INSTANCE_OF: &str = "instance_of";
/// See [`INVOLVES`].
const SUPERSEDES: &str = "supersedes";
/// See [`INVOLVES`].
const DERIVED_FROM: &str = "derived_from";

/// `value` is on the scale of dimension `dim`.
fn on_scale(dim: &str, value: &str) -> bool {
    match pack::quality(dim).map(|q| q.scale) {
        Some(Scale::Ordinal(words)) => words.contains(&value),
        Some(Scale::Numeric { min, max, .. }) => value
            .trim()
            .trim_end_matches('%')
            .parse::<f64>()
            .is_ok_and(|v| v.is_finite() && (min..=max).contains(&v)),
        None => false,
    }
}

/// Adds `id` at `at` to a memory's dated evidence (the newest
/// [`event::EVIDENCE_KEPT`] and the total); `false` when it is there
/// already.
pub fn add_evidence(props: &mut Value, id: &str, at: i64) -> bool {
    event::add_evidence(props, id, at)
}
