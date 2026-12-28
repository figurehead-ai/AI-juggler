//! The registry's own checks (Bot memory v2 §4, §11.9): every row holds
//! together, keys round-trip, aliases resolve, an unknown kind is
//! refused.

use std::collections::BTreeSet;

use juggler_core::storage::memory::world as stored;

use super::*;

fn zone() -> jiff::tz::TimeZone {
    jiff::tz::TimeZone::get("Europe/Berlin").unwrap()
}

/// 2026-12-14 09:30 in Berlin.
const MON_0930: i64 = 1_797_237_000_000;

#[test]
fn every_name_means_one_thing() {
    let mut seen = BTreeSet::new();
    for (name, _) in names() {
        assert!(seen.insert(name), "{name} is registered twice");
        assert!(
            !name.is_empty() && name.chars().all(|c| c.is_ascii_lowercase() || c == '_'),
            "{name}: a name is lower case words joined by _"
        );
    }
    let prefixes: BTreeSet<&str> = kinds().iter().map(|k| k.prefix).collect();
    assert_eq!(
        prefixes.len(),
        kinds().len(),
        "two kinds share a key prefix"
    );
}

#[test]
fn every_node_kind_is_valid() {
    let link_names: BTreeSet<&str> = links().iter().map(|l| l.name).collect();
    for k in kinds() {
        let n = k.name;
        assert!(k.half_life > 0.0, "{n}: no half-life");
        assert!((0.0..=1.0).contains(&k.importance), "{n}: importance");
        assert!(
            !k.word.is_empty() && !k.plural.is_empty() && !k.a_word.is_empty(),
            "{n}: words"
        );
        assert!(k.sort != Sort::Quality, "{n}: a quality is never a node");
        for walk in k.walk {
            assert!(
                link_names.contains(walk.link),
                "{n} walks {} (undeclared)",
                walk.link
            );
            assert!((0.0..=1.0).contains(&walk.decay), "{n}: decay");
        }
        for (link, _) in k.max_links {
            assert!(link_names.contains(link), "{n}: max_links on {link}");
        }
        for q in k.questions {
            assert!(
                q.contains("{name}") && q.ends_with('?'),
                "{n}: question {q}"
            );
        }
        if k.sort == Sort::Entity {
            assert!(
                !k.strong_key.is_empty(),
                "{n}: an entity names its strong key"
            );
            // 0.5.10 (AJ-E3886, §13.8): its name is in the keyword index.
            assert!(k.searchable, "{n}: an entity's name is searchable");
        } else {
            assert!(
                k.strong_key.is_empty() && k.alias_keys.is_empty(),
                "{n}: keys are an entity's"
            );
            assert!(!k.self_named && !k.cited_by_turns && k.row.is_none(), "{n}");
            assert!(k.dormant_after.is_none() && k.retire_when.is_none(), "{n}");
        }
    }
    // Every v2 sort that is a node has its node kind.
    for sort in Sort::ALL {
        if let Some(node) = sort.node_kind() {
            assert_eq!(kind(node).map(|k| k.sort), Some(sort), "{node}");
        }
    }
    for l in links() {
        for end in l.from.iter().chain(l.to) {
            assert!(kind(end).is_some(), "link {} names {end}, no kind", l.name);
        }
    }
    pack().unwrap();
}

#[test]
fn every_event_kind_is_valid() {
    let mut notices = BTreeSet::new();
    for e in events() {
        let n = e.name;
        let subject = e.roles.iter().find(|r| r.name == e.subject_role);
        assert!(
            subject.is_some_and(|r| r.required),
            "{n}: its subject is a required role"
        );
        let mut roles = BTreeSet::new();
        for r in e.roles {
            assert!(roles.insert(r.name), "{n}: role {} twice", r.name);
            assert!(is_entity(r.kind), "{n}: role {} is no entity kind", r.name);
            assert!((0.0..=1.0).contains(&r.share), "{n}: share");
        }
        for q in e.qualities {
            assert!(quality(q).is_some(), "{n}: quality {q} undeclared");
        }
        if let Some(word) = e.outcome {
            assert!(
                e.qualities.contains(&"outcome"),
                "{n}: an outcome carries the dimension"
            );
            assert!(valence("outcome", word).is_some(), "{n}: outcome {word}");
        }
        assert!(
            e.sentence.contains("{subject}"),
            "{n}: its sentence names its subject"
        );
        for p in placeholders(e.sentence) {
            assert!(
                p == "subject"
                    || roles.contains(p)
                    || e.qualities.contains(&p)
                    || e.fields.contains(&p),
                "{n}: {{{p}}} is no role, quality or field"
            );
        }
        assert!(
            e.retention > 0.0 && e.half_life > 0.0 && e.pattern_min >= 1,
            "{n}"
        );
        assert!((0.0..=1.0).contains(&e.importance), "{n}: importance");
        assert!(!e.sources.is_empty(), "{n}: nothing writes it");
        for s in e.sources {
            if let Source::Notice { kind, key_suffix } = s {
                assert!(
                    notices.insert((*kind, *key_suffix)),
                    "{n}: notice {kind} is two events"
                );
            }
        }
    }
}

#[test]
fn every_predicate_quality_and_form_is_valid() {
    for p in predicates() {
        let n = p.name;
        assert!(
            p.sentence.contains("{subject}")
                && (p.sentence.contains("{object}") || p.sentence.contains("{rest}")),
            "{n}"
        );
        for s in p.subjects {
            assert!(kind(s).is_some(), "{n}: subject {s}");
        }
        let objects: &[&str] = match p.object {
            Object::Kinds(k) => k,
            Object::Value => &[],
        };
        for o in objects {
            assert!(kind(o).is_some(), "{n}: object {o}");
        }
        if let Some(link) = p.link {
            let spec = links().iter().find(|l| l.name == link);
            assert!(spec.is_some(), "{n}: link {link} undeclared");
            let spec = spec.unwrap();
            for s in p.subjects {
                assert!(
                    spec.from.is_empty() || spec.from.contains(s),
                    "{n}: {s} can't be its link's source"
                );
            }
            for o in objects {
                assert!(
                    spec.to.is_empty() || spec.to.contains(o),
                    "{n}: {o} can't be its link's target"
                );
            }
        }
        assert!(
            p.live || p.link.is_none() || n == "prefers",
            "{n}: a learned fact is a State"
        );
        for (s, o, _) in p.from_records {
            assert!(
                p.subjects.contains(s) && objects.contains(o),
                "{n}: {s} → {o}"
            );
        }
        assert!((0.0..=1.0).contains(&p.importance), "{n}");
    }
    for q in qualities() {
        match q.scale {
            Scale::Ordinal(words) => assert_eq!(words.len(), q.words.len(), "{}", q.name),
            Scale::Numeric { min, max, .. } => {
                assert!(
                    min < max && q.words.len() == 1 && q.words[0].contains("{value}"),
                    "{}",
                    q.name
                );
            }
        }
    }
    for f in forms() {
        assert!(
            matches!(f.sort, Sort::Note | Sort::Commitment | Sort::Procedure),
            "{}",
            f.name
        );
        for p in placeholders(f.sentence) {
            assert!(f.fields.contains(&p), "{}: {{{p}}} is no field", f.name);
        }
    }
}

/// Every entity a record names, and every Bot row that is an entity's,
/// is a registered entity kind.
#[test]
fn the_records_kinds_are_registered() {
    use juggler_core::storage::memory::EntityKind;
    for k in [
        EntityKind::Session,
        EntityKind::App,
        EntityKind::Project,
        EntityKind::Pool,
        EntityKind::Account,
    ] {
        assert!(is_entity(k.as_str()), "{}", k.as_str());
    }
    for row in ["session", "task", "account", "pool", "app", "project"] {
        assert_eq!(entity_of_row(row).map(|k| k.name), Some(row));
    }
    assert!(entity_of_row("memory").is_none() && entity_of_row("feed_item").is_none());
}

#[test]
fn entity_keys_round_trip() {
    for k in entity_kinds() {
        for id in [
            "s-1",
            "Claude Work",
            "~starts-like-a-hash",
            &"x".repeat(300),
        ] {
            let key = entity_key(k, id).unwrap();
            assert!(gyrus::key_like(&key), "{key}");
            assert_eq!(kind_of_key(&key).map(|r| r.name), Some(k));
            assert!(stored::entity_matches(k, id, &key), "{k} {id}");
            assert_eq!(key, stored::entity_key(k, id), "the one encoding");
            let id_back = (key != format!("{k}:{id}")).then_some(id);
            assert_eq!(
                rekey(&key, id_back, &NoAliases).as_deref(),
                Some(key.as_str())
            );
        }
    }
    assert_eq!(entity_key("session", "s-1").as_deref(), Some("session:s-1"));
    assert_eq!(
        kind_of_key("turn:t-1").map(|k| k.name),
        Some("turn_summary")
    );
}

#[test]
fn aliases_resolve_to_the_strong_key() {
    let map = AliasMap::new()
        .with("account", "folder-work", "acct-work")
        .with("account", "Claude Work", "acct-work")
        .with("session", "s-old", "s-new");
    let work = entity_key("account", "acct-work").unwrap();
    assert_eq!(
        entity_key_in("account", "folder-work", &map).as_deref(),
        Some(work.as_str())
    );
    assert_eq!(
        entity_key_in("account", "acct-work", &map).as_deref(),
        Some(work.as_str())
    );
    // An old folder key, plain or hashed, re-keys to its Account.
    assert_eq!(
        rekey("account:folder-work", None, &map).as_deref(),
        Some(work.as_str())
    );
    let hashed = entity_key("account", "Claude Work").unwrap();
    assert_eq!(
        rekey(&hashed, Some("Claude Work"), &map).as_deref(),
        Some(work.as_str())
    );
    assert_eq!(
        rekey(&hashed, None, &map),
        None,
        "a hashed key needs its id"
    );
    // A kind that declares no aliases takes its id as it is.
    assert_eq!(
        entity_key_in("session", "s-old", &map).as_deref(),
        Some("session:s-old")
    );
}

/// §5: every id space an entity kind lists as an alias is a row: it
/// names that kind, and the entity it is itself links to it by a
/// declared link.
#[test]
fn every_alias_space_is_a_row_that_holds_together() {
    for k in kinds() {
        for space in k.alias_keys {
            let row = alias_kind(space);
            assert!(row.is_some(), "{}: alias {space} has no row", k.name);
            let row = row.unwrap();
            assert_eq!(row.of, k.name, "{space} names another kind");
        }
    }
    for row in alias_kinds() {
        let of = entity(row.of);
        assert!(of.is_some(), "{}: names no entity", row.name);
        let of = of.unwrap();
        assert!(
            of.alias_keys.contains(&row.name),
            "{}: {} doesn't list it",
            row.name,
            of.name
        );
        if let Some(is) = row.is {
            assert!(is_entity(is), "{}: is {is}, not an entity", row.name);
            let link = row
                .link
                .expect("an id that is an entity links to what it names");
            let link = links()
                .iter()
                .find(|l| l.name == link)
                .expect("a declared link");
            assert!(
                link.from.contains(&is) && link.to.contains(&row.of),
                "{}: {} can't join them",
                row.name,
                link.name
            );
        }
    }
}

/// §5: every entity kind the records hold is retired when its source is
/// gone, never kept live as a pointer nothing resolves.
#[test]
fn every_records_entity_has_a_lifecycle() {
    for k in kinds()
        .iter()
        .filter(|k| k.sort == Sort::Entity && k.row.is_some())
    {
        assert!(
            k.dormant_after.is_some() && k.retire_when.is_some(),
            "{}: no lifecycle",
            k.name
        );
        let (dormant, retire) = (k.dormant_after.unwrap(), k.retire_when.unwrap());
        assert!(dormant > 0.0 && retire > 0.0, "{}", k.name);
    }
}

#[test]
fn an_unknown_kind_is_refused() {
    assert_eq!(entity_key("widget", "x"), None);
    assert_eq!(entity_key("memory", "x"), None, "a memory isn't an entity");
    assert_eq!(
        entity_key("session", " "),
        None,
        "an empty id names nothing"
    );
    assert_eq!(rekey("widget:x", None, &NoAliases), None);
    assert_eq!(
        event_key("widget_broke", "session:s-1", MON_0930, &zone()),
        None
    );
    assert_eq!(pattern_key("widget_broke", "session:s-1"), None);
    assert_eq!(state_key("likes", "user:me", "tea"), None);
    assert_eq!(form_key("scribble", &["x"]), None);
    assert_eq!(sort_of("widget"), None);
    assert!(kind("widget").is_none() && event("widget").is_none());
}

#[test]
fn memory_keys_are_one_per_bucket_subject_and_fact() {
    let z = zone();
    let work = entity_key("account", "acct-work").unwrap();
    let at = |ms: i64| event_key("limit_hit", &work, ms, &z).unwrap();
    assert_eq!(at(MON_0930), at(MON_0930 + 3_600_000), "same day, one node");
    assert_ne!(
        at(MON_0930),
        at(MON_0930 + 86_400_000),
        "the next day, another"
    );
    assert!(at(MON_0930).starts_with("event:"));
    assert_eq!(
        pattern_key("limit_hit", &work).as_deref(),
        Some("pattern:limit_hit:account:acct-work")
    );
    assert_eq!(
        state_key("language_is", "user:me", "English"),
        state_key("language_is", "user:me", " english ")
    );
    assert_ne!(
        state_key("language_is", "user:me", "English"),
        state_key("language_is", "user:me", "German")
    );
    let watch = form_key("watch", &["user:me", "Work passes 80%", "tell me"]).unwrap();
    assert_eq!(
        Some(watch.clone()),
        form_key("watch", &["user:me", "work  passes 80%", "Tell me"])
    );
    assert!(watch.starts_with("commitment:"));
    assert!(form_key("said", &["note-1"]).unwrap().starts_with("note:"));
    assert!(
        form_key("learned_rule", &["a session stalls", "check its account"])
            .unwrap()
            .starts_with("procedure:")
    );
}

#[test]
fn buckets_follow_the_users_clock() {
    let z = zone();
    assert_eq!(
        bucket_key(Bucket::Day, MON_0930, &z).as_deref(),
        Some("2026-12-14")
    );
    assert_eq!(
        bucket_key(Bucket::Hour, MON_0930, &z).as_deref(),
        Some("2026-12-14T09")
    );
    assert_eq!(
        bucket_key(Bucket::Week, MON_0930, &z).as_deref(),
        Some("2026-W51")
    );
}

#[test]
fn lookups_answer_for_every_table() {
    assert_eq!(sort_of("session"), Some(Sort::Entity));
    assert_eq!(sort_of("limit_hit"), Some(Sort::Event));
    assert_eq!(sort_of("uses_account"), Some(Sort::State));
    assert_eq!(sort_of("outcome"), Some(Sort::Quality));
    assert_eq!(sort_of("watch"), Some(Sort::Commitment));
    assert_eq!(sort_of("learned_rule"), Some(Sort::Procedure));
    assert_eq!(valence("outcome", "bad"), Some(-1));
    assert_eq!(valence("outcome", "ok"), Some(0));
    assert_eq!(valence("outcome", "good"), Some(1));
    assert_eq!(valence("level", "high"), None);
    assert_eq!(
        event_for_notice("pr", "pr:gh/web#4:merged").map(|e| e.name),
        Some("pr_merged")
    );
    assert!(event_for_notice("pr", "pr:gh/web#4:closed").is_none());
    assert!(event_for_notice("digest", "d").is_none());
    assert!(embedded_kinds().contains(&"session") && !embedded_kinds().contains(&"turn_summary"));
}

#[test]
fn sentences_are_whole_or_not_said() {
    let fill = |name: &str| (name == "subject").then(|| "Account \u{201c}Work\u{201d}".to_owned());
    let limit = event("limit_hit").unwrap();
    assert_eq!(
        render(limit.sentence, fill).as_deref(),
        Some("Account \u{201c}Work\u{201d} hit its usage limit")
    );
    assert_eq!(
        pattern_sentence("limit_hit", 7, 5, "1 Dec", fill).as_deref(),
        Some("Account \u{201c}Work\u{201d} hit its usage limit 7 times on 5 days since 1 Dec")
    );
    assert_eq!(
        render(event("switch_done").unwrap().sentence, fill),
        None,
        "no {{to_account}}"
    );
    assert_eq!(
        render("{subject}", |_| Some("  ".to_owned())),
        None,
        "an empty name"
    );
    assert_eq!(pattern_sentence("limit_hit", 0, 0, "1 Dec", fill), None);
}

#[test]
fn the_ui_gets_every_kind() {
    let info = registry_info();
    assert_eq!(info.kinds.len(), kinds().len());
    assert_eq!(info.events.len(), events().len());
    assert_eq!(info.sorts.len(), 8);
    assert!(info.events.iter().all(|e| is_entity(&e.subject_kind)));
}

/// Every kind's `name_from` is a resolver the live table holds, and
/// every resolver is some kind's.
#[test]
fn every_name_from_has_its_resolver() {
    let resolvers = super::super::resolve::resolvers();
    for k in kinds().iter().filter(|k| !k.name_from.is_empty()) {
        assert!(
            resolvers.contains(&k.name_from),
            "{}: no resolver {}",
            k.name,
            k.name_from
        );
    }
    for r in &resolvers {
        assert!(
            kinds().iter().any(|k| k.name_from == *r),
            "resolver {r} names no kind"
        );
    }
}

/// A Bot row kind's wire name is serde's.
#[test]
fn row_kinds_wire_names_are_serdes() {
    use crate::features::bot::dto::BotRowKind;
    for row in [
        BotRowKind::Session,
        BotRowKind::Task,
        BotRowKind::Account,
        BotRowKind::Memory,
        BotRowKind::FeedItem,
        BotRowKind::Pool,
        BotRowKind::App,
        BotRowKind::Project,
    ] {
        assert_eq!(serde_json::to_value(row).unwrap(), row.wire());
    }
}

/// The memory screen's rows come from the registry (§9): the listed
/// kinds are the memory sorts' (never an entity, never an event), each
/// says its words some way, a record kind's row is on a listed sort, and
/// every link kind has its words on the map.
#[test]
fn the_screen_reads_its_rows_and_words_from_the_registry() {
    use super::super::pack::{Said, link_words, listed_kinds, record_sort, records};
    let listed: Vec<&str> = listed_kinds().map(|k| k.name).collect();
    assert!(!listed.is_empty());
    for k in listed_kinds() {
        assert!(k.sort.listed(), "{}", k.name);
        assert_ne!(k.said, Said::Pointer, "{}", k.name);
    }
    for k in kinds() {
        if k.sort == Sort::Entity {
            assert_eq!(k.said, Said::Pointer, "{}: an entity is a chip", k.name);
            assert!(!listed.contains(&k.name));
        }
        if k.sort == Sort::Event {
            assert!(
                !listed.contains(&k.name),
                "{}: an event is evidence",
                k.name
            );
        }
    }
    // Exactly the self-named entity is the user.
    let named: Vec<&str> = kinds()
        .iter()
        .filter(|k| k.self_named)
        .map(|k| k.name)
        .collect();
    assert_eq!(named, ["user"]);
    for r in records() {
        assert!(r.sort.listed(), "{}", r.name);
        assert!(
            juggler_core::storage::memory::Kind::parse(r.name).is_some(),
            "{}: a record kind",
            r.name
        );
    }
    assert_eq!(record_sort("asked"), None, "a question asked is no row");
    for l in links() {
        assert_ne!(link_words(l.name), "linked to", "{}: words", l.name);
    }
    for s in Sort::ALL {
        assert_eq!(Sort::of_code(s.code()), Some(s));
        assert_eq!(
            serde_json::to_value(s).unwrap(),
            serde_json::json!(s.code())
        );
    }
}

/// 0.5.11: the English words a told memory goes by are exactly the
/// `memory` and `note` rows' word and plural (the forget card's check
/// reads them from here, never a list of its own).
#[test]
fn memory_words_are_the_memory_and_note_rows_words() -> Result<(), Box<dyn std::error::Error>> {
    let mut words = Vec::new();
    for name in ["memory", "note"] {
        let row = kind(name).ok_or("no such kind")?;
        words.push(row.word.to_lowercase());
        words.push(row.plural.to_owned());
    }
    assert_eq!(MEMORY_WORDS_EN, words.as_slice());
    Ok(())
}
