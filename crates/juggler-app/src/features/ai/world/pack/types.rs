//! The registry's row types (Bot memory v2 §3, §4): the eight sorts, fixed
//! in code, and one row type per thing a kind declares. Every row is a
//! `const` value, so the registry is data compiled into the binary.

use gyrus::{Dir, TierRules};

/// What kind of memory something is (`bot-memory-v2.md` §3, from the
/// research: continuants, occurrents, their generalisation, facts over
/// time, dependent qualities, the user's words, intentions and know-how).
/// Fixed in code, because each has its own rules for identity, repeats,
/// time and decay; the kinds inside a sort are data.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, serde::Serialize, ts_rs::TS)]
#[serde(rename_all = "snake_case")]
#[ts(
    export,
    rename = "MemorySort",
    export_to = "../../../ui/src/types/generated/"
)]
pub enum Sort {
    /// A thing that persists: one node per thing, by its strong key.
    Entity,
    /// Something that happened, with roles: one node per bucket.
    Event,
    /// Repeats of one event kind about one subject, consolidated.
    Pattern,
    /// A fact that holds over a time.
    State,
    /// A characterisation; never its own node, always on a bearer.
    Quality,
    /// What the user told Bot, in their words.
    Note,
    /// Something to do or watch for later.
    Commitment,
    /// How to do something, or a learned rule of behaviour.
    Procedure,
}

impl Sort {
    /// Every sort, in the order the screen groups them.
    pub const ALL: [Self; 8] = [
        Self::Entity,
        Self::Event,
        Self::Pattern,
        Self::State,
        Self::Quality,
        Self::Note,
        Self::Commitment,
        Self::Procedure,
    ];

    /// The gyrus node kind a v2 memory of this sort is stored as (an
    /// entity is stored as its own kind; a quality is never a node).
    #[must_use]
    pub const fn node_kind(self) -> Option<&'static str> {
        match self {
            Self::Entity | Self::Quality => None,
            Self::Event => Some("event"),
            Self::Pattern => Some("pattern"),
            Self::State => Some("state"),
            Self::Note => Some("note"),
            Self::Commitment => Some("commitment"),
            Self::Procedure => Some("procedure"),
        }
    }

    /// Its memories are the memory screen's rows (§9: Patterns, States,
    /// Notes, Commitments and Procedures, reflections among them). An
    /// entity is a row's chip, an event its dated evidence, a quality a
    /// word on its bearer: none is a row of its own.
    #[must_use]
    pub const fn listed(self) -> bool {
        matches!(
            self,
            Self::Pattern | Self::State | Self::Note | Self::Commitment | Self::Procedure
        )
    }

    /// Its code, as the wire and the screen's filter say it.
    #[must_use]
    pub const fn code(self) -> &'static str {
        match self {
            Self::Entity => "entity",
            Self::Event => "event",
            Self::Pattern => "pattern",
            Self::State => "state",
            Self::Quality => "quality",
            Self::Note => "note",
            Self::Commitment => "commitment",
            Self::Procedure => "procedure",
        }
    }

    /// The sort a code names.
    #[must_use]
    pub fn of_code(code: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|s| s.code() == code)
    }

    /// The word the memory screen's second line says for it (§9).
    #[must_use]
    pub const fn word(self) -> &'static str {
        match self {
            Self::Entity => "Thing",
            Self::Event => "Event",
            Self::Pattern => "Pattern",
            Self::State => "Fact",
            Self::Quality => "Quality",
            Self::Note => "You said",
            Self::Commitment => "Watch",
            Self::Procedure => "Rule",
        }
    }
}

/// The word for a reflection (a State or Procedure Bot wrote while idle,
/// `authority = model`, §3): its row says Bot noticed it.
pub const REFLECTION_WORD: &str = "Bot noticed";

/// The memory screen's code for a reflection (its filter and its rows'
/// sort): any listed memory the model wrote, whatever its sort.
pub const REFLECTION: &str = "reflection";

/// Where a node's words come from, so the memory screen and the map say
/// it without a `match` over kind names (§9: "each row's first line is
/// the sentence Bot itself uses").
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Said {
    /// A pointer: it holds no words; it is named from its name snapshot
    /// (an entity: a row's chip, never a row).
    Pointer,
    /// The ADR-0037 record it points at holds them (`memory:<subject>`).
    Record,
    /// The Chat turn it points at holds them (the question).
    Turn,
    /// Its own trusted label (a Note's, a Watch's or a Rule's sentence,
    /// written whole by the write path).
    Label,
    /// Its event kind's sentence, how often, on how many days, since when
    /// ([`super::super::outcome_reason::pattern_line`]).
    Pattern,
    /// Its event kind's sentence, how often in its bucket and when.
    Event,
    /// Its predicate's sentence, subject and object named.
    State,
}

/// An ADR-0037 record kind a `memory` node points at, and the sort its
/// row is on the memory screen (§10a: told notes and preferences are
/// Notes, a watch is a Commitment, what was noticed from the user's own
/// actions is a Pattern of their behaviour). A record kind not here is
/// no row (a question, an answer, a digest: their turns and reports
/// show them).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RecordKind {
    /// The record kind (`juggler_core`'s `Kind` code).
    pub name: &'static str,
    /// The sort its row is.
    pub sort: Sort,
}

/// A kind's family on the memory map: its colour group (the map's
/// categorical marks, COL-10).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, ts_rs::TS)]
#[serde(rename_all = "snake_case")]
#[ts(
    export,
    rename = "MemoryFamily",
    export_to = "../../../ui/src/types/generated/"
)]
pub enum Family {
    /// What the user or Bot keeps.
    Memory,
    /// Questions and the conversation.
    Asked,
    /// Facts and rules.
    Fact,
    /// AI Juggler's own records (the entities).
    Record,
}

/// One link a kind's walk follows, as data ([`gyrus::WalkRule`]).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Walk {
    /// The link kind.
    pub link: &'static str,
    /// Which way.
    pub dir: Dir,
    /// How far from the seed it still applies.
    pub depth: u8,
    /// The best K kept per step.
    pub keep: u16,
    /// The step's decay, 0..=1.
    pub decay: f32,
}

impl Walk {
    /// Follows `link` outwards (decay 0.7, gyrus's default).
    #[must_use]
    pub const fn out(link: &'static str, depth: u8, keep: u16) -> Self {
        Self {
            link,
            dir: Dir::Out,
            depth,
            keep,
            decay: 0.7,
        }
    }

    /// Follows `link` inwards.
    #[must_use]
    pub const fn inward(link: &'static str, depth: u8, keep: u16) -> Self {
        Self {
            dir: Dir::In,
            ..Self::out(link, depth, keep)
        }
    }

    /// Follows `link` either way.
    #[must_use]
    pub const fn both(link: &'static str, depth: u8, keep: u16) -> Self {
        Self {
            dir: Dir::Both,
            ..Self::out(link, depth, keep)
        }
    }

    /// With this step's decay.
    #[must_use]
    pub const fn decay(mut self, decay: f32) -> Self {
        self.decay = decay;
        self
    }

    /// As gyrus takes it.
    #[must_use]
    pub fn rule(&self) -> gyrus::WalkRule {
        let rule = match self.dir {
            Dir::Out => gyrus::WalkRule::out(self.link, self.depth, self.keep),
            Dir::In => gyrus::WalkRule::inward(self.link, self.depth, self.keep),
            Dir::Both => gyrus::WalkRule::both(self.link, self.depth, self.keep),
        };
        rule.decay(self.decay)
    }
}

/// A tier rule that never archives (what the user stated, entities).
pub const KEEP: TierRules = TierRules {
    promote_short_after: 2,
    promote_mid_after: 5,
    demote_after_days: 30.0,
    archive_after_days: None,
};

/// ADR-0037 §2's tiers for what was asked: idle 30 days decays, 30 more
/// archives (kept, out of walks, rather than deleted).
pub const ASKED: TierRules = TierRules {
    promote_short_after: 2,
    promote_mid_after: 5,
    demote_after_days: 30.0,
    archive_after_days: Some(60.0),
};

/// gyrus's default tiers (a kind that declares none).
pub const DEFAULT_TIERS: TierRules = ASKED;

/// One node kind: a gyrus kind, its sort, its words and its rules. An
/// entity kind fills the identity fields too (§4, §5).
#[derive(Clone, Copy, Debug, PartialEq)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "a row of declared rules, each a yes or no of its own"
)]
pub struct NodeKind {
    /// Its name (the gyrus kind).
    pub name: &'static str,
    /// What kind of memory it is.
    pub sort: Sort,
    /// What its node keys start with, before the `:` (its name, except a
    /// turn's summary: `turn:`).
    pub prefix: &'static str,
    /// The word for one ("Session").
    pub word: &'static str,
    /// The word for many ("sessions").
    pub plural: &'static str,
    /// One of it, as a sentence starts ("A session").
    pub a_word: &'static str,
    /// Its colour group on the map.
    pub family: Family,
    /// Recency half-life, days.
    pub half_life: f64,
    /// How much a node of it matters until something sets it, 0..=1.
    pub importance: f32,
    /// Dreaming asks the model how much a node of it matters.
    pub rated: bool,
    /// Tier movement.
    pub tiers: TierRules,
    /// Near-duplicates may be merged by the idle pass.
    pub mergeable: bool,
    /// Its label goes in the keyword index.
    pub searchable: bool,
    /// Its words are embedded for whole-prompt search (graph meaning).
    pub embedded: bool,
    /// The links a walk follows from it.
    pub walk: &'static [Walk],
    /// At most this many links of a kind from one node.
    pub max_links: &'static [(&'static str, u32)],
    /// Its reasoning questions, `{name}` filled with the node's name.
    pub questions: &'static [&'static str],
    /// The resolver that reads its node now (a module's, keyed in
    /// [`super::super::resolve`]'s table); empty: none (structure only).
    pub name_from: &'static str,
    /// Entity: the id that names it (an Account's subscription id).
    pub strong_key: &'static str,
    /// Entity: the other ids that may name it (folder ids, old key
    /// shapes), resolved to the strong key by [`super::entity_key_in`].
    pub alias_keys: &'static [&'static str],
    /// Entity: unseen this many days, it is dormant (`None`: never).
    pub dormant_after: Option<f64>,
    /// Entity: unresolved by its module this many days, it is retired,
    /// its name kept (`None`: never).
    pub retire_when: Option<f64>,
    /// Entity: an answer that cites a record of it links the turn to it.
    pub cited_by_turns: bool,
    /// Where its words come from (the screen's rows, the map's names).
    pub said: Said,
    /// An entity whose word is its name (the user: "You"); every other
    /// entity is named from its name snapshot, or isn't said.
    pub self_named: bool,
    /// Entity: the Bot row kind (wire name) whose rows are records of it.
    pub row: Option<&'static str>,
    /// Entity: its name is the part of its record's title before
    /// " · " (the rest is detail: "web · started 2:54 AM", "api · all
    /// sessions"); its node's label, in the keyword index, is the name
    /// alone (0.5.10, AJ-E3886).
    pub name_head: bool,
    /// The nouns that name one node of it as a whole, per language code
    /// ("a picture of you" names the user's node), so a check asks "does
    /// this phrase name a held record?" of the kind, never of a list of
    /// its own (bot-v3 §3.6).
    pub whole: &'static [(&'static str, &'static [&'static str])],
    /// The phrases that name one node of it in the third person, per
    /// language code ("the user" is the user's node, said as Bot's prompt
    /// says it), so a check reads them as the kind's own word.
    pub aliases: &'static [(&'static str, &'static [&'static str])],
    /// The acts that change a node of it, per language code, each as
    /// [`ActForms`] ("stop", "stopped", "stopping"): AI Juggler's acts on
    /// it, which Bot only drafts. Bot saying one done or under way with no
    /// act tool run this turn claims an act no tool did (bot-v3 §3.6's
    /// hard tier); saying it will do one is a note.
    pub acts: &'static [(&'static str, &'static [ActForms])],
    /// The nouns its lines' facts are spoken of with, per language code
    /// (an Account's "% left" line answers "room" and "usage"): a line of
    /// the kind is read with them (bot-v3 §3.6, the reviewer's ruling).
    pub nouns: &'static [(&'static str, &'static [&'static str])],
}

/// An act's forms: its base ("stop"), said done ("stopped"), and under
/// way ("stopping"; empty in a language with no such form).
pub type ActForms = (&'static str, &'static str, &'static str);

impl NodeKind {
    /// A kind of `sort` named `name`: the defaults gyrus gives a kind
    /// (half-life 30, importance 0.3, searchable, ADR-0037's tiers).
    #[must_use]
    pub const fn new(name: &'static str, sort: Sort) -> Self {
        Self {
            name,
            sort,
            prefix: name,
            word: name,
            plural: name,
            a_word: name,
            family: Family::Record,
            half_life: 30.0,
            importance: 0.3,
            rated: false,
            tiers: DEFAULT_TIERS,
            mergeable: false,
            searchable: true,
            embedded: false,
            walk: &[],
            max_links: &[],
            questions: &[],
            name_from: "",
            strong_key: "",
            alias_keys: &[],
            dormant_after: None,
            retire_when: None,
            cited_by_turns: false,
            said: Said::Label,
            self_named: false,
            row: None,
            name_head: false,
            whole: &[],
            aliases: &[],
            acts: &[],
            nouns: &[],
        }
    }

    /// An entity kind: a pointer node (its state read now by `name_from`,
    /// never stored), never archived, keyed by `strong_key`; its label is
    /// its name as last synced, in the keyword index (0.5.10, AJ-E3886:
    /// Bot memory v2 §13.8, so phrase search reaches the graph).
    #[must_use]
    pub const fn entity(
        name: &'static str,
        strong_key: &'static str,
        name_from: &'static str,
    ) -> Self {
        Self {
            strong_key,
            name_from,
            said: Said::Pointer,
            tiers: KEEP,
            ..Self::new(name, Sort::Entity)
        }
    }

    /// With its words: one, many, and one as a sentence starts.
    #[must_use]
    pub const fn words(
        mut self,
        word: &'static str,
        plural: &'static str,
        a_word: &'static str,
    ) -> Self {
        self.word = word;
        self.plural = plural;
        self.a_word = a_word;
        self
    }
}

/// One role of an event kind: who or what took part (`FrameNet`'s frame
/// elements; Parsons' thematic roles).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Role {
    /// The role's name (`account`, `from_account`).
    pub name: &'static str,
    /// The entity kind that fills it.
    pub kind: &'static str,
    /// An event without it isn't written.
    pub required: bool,
    /// How much of the event's outcome the entity in this role feels,
    /// 0..=1 (a session's failure is felt fully by the session, 0.6 by
    /// its project).
    pub share: f32,
}

impl Role {
    /// A required role filled by an entity of `kind`, felt fully.
    #[must_use]
    pub const fn of(name: &'static str, kind: &'static str) -> Self {
        Self {
            name,
            kind,
            required: true,
            share: 1.0,
        }
    }

    /// An optional role.
    #[must_use]
    pub const fn maybe(name: &'static str, kind: &'static str) -> Self {
        Self {
            required: false,
            ..Self::of(name, kind)
        }
    }

    /// Felt this much of the outcome.
    #[must_use]
    pub const fn share(mut self, share: f32) -> Self {
        self.share = share;
        self
    }
}

/// The span one event node covers: repeats inside it add to its count.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, ts_rs::TS)]
#[serde(rename_all = "snake_case")]
#[ts(
    export,
    rename = "MemoryBucket",
    export_to = "../../../ui/src/types/generated/"
)]
pub enum Bucket {
    /// An hour of the user's clock.
    Hour,
    /// A day of the user's clock.
    Day,
    /// An ISO week.
    Week,
}

/// What writes an event kind (§7.1).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Source {
    /// A notice of this kind (Needs you, Earlier), only when its key ends
    /// with `key_suffix` if one is given (a pull request merged, not
    /// closed).
    Notice {
        /// The notice kind.
        kind: &'static str,
        /// What its key must end with.
        key_suffix: Option<&'static str>,
    },
    /// A module's own records, by code ("sessions", "accounts").
    Module(&'static str),
    /// The user, through Bot (remember, watches, settings).
    User,
    /// Dreaming's reflections (the model, on probation).
    Model,
}

/// An event kind (§4): its roles, bucket, qualities, retention and words.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct EventKind {
    /// Its name (`limit_hit`).
    pub name: &'static str,
    /// Who or what took part.
    pub roles: &'static [Role],
    /// The role its node is about (one of `roles`, required).
    pub subject_role: &'static str,
    /// The span one node covers.
    pub bucket: Bucket,
    /// The quality dimensions it carries ([`QualityDim`] names).
    pub qualities: &'static [&'static str],
    /// The other values its sentence may name, kept in its props ("what"
    /// for a habit noticed).
    pub fields: &'static [&'static str],
    /// The outcome it has unless its record says otherwise (a word of the
    /// `outcome` dimension), if it is one.
    pub outcome: Option<&'static str>,
    /// Days until its events compact into their Pattern.
    pub retention: f64,
    /// Occurrences before its Pattern shows on the memory screen (a
    /// severe single event shows at once).
    pub pattern_min: u32,
    /// What happened, `{subject}` its subject's name, `{role}` another
    /// role's ("{subject} hit its usage limit").
    pub sentence: &'static str,
    /// Recency half-life, days.
    pub half_life: f64,
    /// How strong one occurrence is, 0..=1.
    pub importance: f32,
    /// What writes it.
    pub sources: &'static [Source],
    /// The roles or fields whose value is part of what happened, beside
    /// its kind and subject (0.5.10, AJ-E3885): one Event per bucket and
    /// one Pattern per (kind, subject, these values). Empty for most
    /// kinds: an Account's limit hits are one Pattern. A kind whose
    /// subject does many different things (the user: what Bot noticed
    /// them do) names the value that tells them apart, so "you acted on
    /// release posts" and "you acted on project web" never fold into one
    /// count.
    pub split_by: &'static [&'static str],
}

/// How many objects a predicate holds for one subject at a time.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cardinality {
    /// One current value: a new one closes the old (`valid_to`).
    Functional,
    /// Any number at once.
    Multi,
}

/// What a predicate's object is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Object {
    /// An entity of one of these kinds.
    Kinds(&'static [&'static str]),
    /// A value (a name, a language, a setting).
    Value,
}

/// A predicate (§4): what a State says holds between a subject and an
/// object.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Predicate {
    /// Its name (`uses_account`).
    pub name: &'static str,
    /// The kinds it may be said of.
    pub subjects: &'static [&'static str],
    /// What it points at.
    pub object: Object,
    /// One value or many.
    pub cardinality: Cardinality,
    /// The app's own records already know it: never stored as a State,
    /// read at context time (§6). Its link, if any, is still written.
    pub live: bool,
    /// The gyrus link kind that carries it between entities, if any.
    pub link: Option<&'static str>,
    /// What it says, `{subject}` and `{object}` filled.
    pub sentence: &'static str,
    /// How much a State of it matters, 0..=1.
    pub importance: f32,
    /// Where the app's records say it: (subject kind, object kind, the
    /// record field holding the object's id).
    pub from_records: &'static [(&'static str, &'static str, Field)],
}

/// A record field that holds a related entity's id.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Field {
    /// Its project.
    Project,
    /// Its App.
    App,
    /// Its pool.
    Pool,
    /// The Account its folder is signed in to (a session's sign-in, read
    /// through the Accounts' folders).
    Account,
    /// The pools it is a member of now (the pools' own membership rules).
    Pools,
    /// The tasks it worked (the tasks' own session links).
    Tasks,
}

/// A quality dimension's scale.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Scale {
    /// Ordered words, lowest first ("bad", "ok", "good").
    Ordinal(&'static [&'static str]),
    /// A number in `unit`, from `min` to `max`.
    Numeric {
        /// What it counts ("%").
        unit: &'static str,
        /// Its least.
        min: f64,
        /// Its most.
        max: f64,
    },
}

/// A quality dimension (§3: a characterisation that needs a bearer).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct QualityDim {
    /// Its name ("outcome").
    pub name: &'static str,
    /// Its scale.
    pub scale: Scale,
    /// How a sentence says each value, in the scale's order ("went
    /// badly", "went as usual", "went well"); a numeric scale's one
    /// template, `{value}` filled.
    pub words: &'static [&'static str],
}

/// A Note, Commitment or Procedure kind (§4): its fields and its words.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FormKind {
    /// Its name (`said`, `watch`, `timing_rule`).
    pub name: &'static str,
    /// Its sort (Note, Commitment or Procedure).
    pub sort: Sort,
    /// The fields a memory of it holds (in its props).
    pub fields: &'static [&'static str],
    /// What it says, its fields filled by name.
    pub sentence: &'static str,
    /// How much one matters, 0..=1.
    pub importance: f32,
}

/// A gyrus link kind and its allowed ends (empty: any kind).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LinkKind {
    /// Its name.
    pub name: &'static str,
    /// The source kinds allowed.
    pub from: &'static [&'static str],
    /// The target kinds allowed.
    pub to: &'static [&'static str],
}

/// Bot memory v2 §5: an id space that names an entity of another kind,
/// as an alias of its strong key: a sign-in folder's id names the
/// Account it is signed in to. The id is an entity of its own too (the
/// folder is a profile: its own Desktop or CLI App), linked to the one it
/// names.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AliasKind {
    /// The id space (what an entity kind's `alias_keys` lists).
    pub name: &'static str,
    /// The entity kind its ids name.
    pub of: &'static str,
    /// The entity kind each id is itself (`None`: only an alias).
    pub is: Option<&'static str>,
    /// The link from that entity to the one it names.
    pub link: Option<&'static str>,
}
