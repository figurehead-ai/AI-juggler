# Bot memory v2: the registry's API (0.5.10, AJ-E3882)

> **Working on Bot? Read [How we make Bot better](bot-strategy.md) first (D-203, D-204).** We recognize what the question is about, search memory, the world model, reasoning questions, guidelines and data by meaning and through the graph, and give the model tools that can do the same. The rest is up to the model. No code ever decides, checks, blocks or changes what Bot answers. Where this page says otherwise, that page wins.

> **What this is:** the contract the other Bot memory v2 workstreams code against (identity, events and patterns, consumers, world model, screen). The design is `bot-memory-v2.md` §3–§4; this page says what to call.
> **Where:** `crates/juggler-app/src/features/ai/world/pack.rs` (the module, `world::pack`) and its rows in `pack/` (`kinds.rs`, `events.rs`, `facts.rs`). Everything below is `world::pack::…`.

## 1. The rule

- **A new kind is a row.** Add it to `pack/kinds.rs`, `pack/events.rs` or `pack/facts.rs`. The registry's tests check it holds together.
- **Never a `match` over kind names outside `pack/` and the adapters.** Read the row instead (`kind(name)?.walk`, `event(name)?.bucket`, `is_entity(name)`).
  - `scripts/check_kinds_as_data.py` fails on a new arm, `matches!`, `==` or name table.
  - Today's leftovers are in `scripts/check_kinds_as_data.baseline`, each with the workstream that removes it. When you remove one, lower its count (`--print` gives the current counts).
- **Every key comes from the key functions** (§4). Never `format!("project:{id}")`.

## 2. Types

| Type | What it is |
|---|---|
| `Sort` | The 8 sorts, fixed in code: `Entity`, `Event`, `Pattern`, `State`, `Quality`, `Note`, `Commitment`, `Procedure`. `Sort::node_kind()` is the gyrus kind a v2 memory of that sort is stored as (`event`, `pattern`, `state`, `note`, `commitment`, `procedure`); an entity is stored as its own kind, and a quality is never a node. `Sort::word()` is the memory screen's word ("Pattern", "Fact", "You said", "Watch", "Rule"). `REFLECTION_WORD` is "Bot noticed". |
| `NodeKind` | A gyrus node kind: `name`, `sort`, `prefix` (`turn` for `turn_summary`), words (`word`, `plural`, `a_word`), `family`, gyrus rules (`half_life`, `importance`, `rated`, `tiers`, `mergeable`, `searchable`, `walk`, `max_links`, `questions`), `embedded`, `name_from` (the resolver in `resolve.rs`'s `NAME_FROM`). Entity-only fields: `strong_key`, `alias_keys`, `dormant_after`, `retire_when` (days), `cited_by_turns`, `row` (the `BotRowKind` wire name), and `listed_when_kept` (0.5.9's screen; the screen workstream retires it), and `name_head` (0.5.10, AJ-E3886: its name in the keyword index is the head before " · ", the detail left out). Every entity is `searchable` since AJ-E3886: its name is its label. |
| `EventKind` | `name`, `roles: &[Role]`, `subject_role`, `bucket: Bucket` (`Hour`/`Day`/`Week`), `qualities`, `fields` (other values its sentence names), `outcome` (default word on the `outcome` dimension), `retention`, `pattern_min`, `sentence`, `half_life`, `importance`, `sources: &[Source]`. |
| `Role` | `name`, `kind` (an entity kind), `required`, `share` (how much of the outcome it feels, 0..=1). |
| `Source` | `Notice { kind, key_suffix }`, `Module(name)`, `User`, `Model`. |
| `Predicate` | `name`, `subjects`, `object: Object` (`Kinds(&[…])` or `Value`), `cardinality` (`Functional`/`Multi`), `live` (never stored as a State, read at context time), `link` (the gyrus link that carries it), `sentence`, `importance`, `from_records: &[(subject, object, Field)]`. A `Field` is a row's own field (`Project`, `App`, `Pool`) or, since AJ-E3886, a relation the sync reads beside the rows (`Account` from the session's folder, `Pools` from the memberships, `Tasks` from the tasks a session works on). |
| `QualityDim` | `name`, `scale: Scale` (`Ordinal(&[…])` lowest first, or `Numeric { unit, min, max }`), `words` (one per ordinal value, or one `{value}` template). |
| `FormKind` | A Note, Commitment or Procedure kind: `name`, `sort`, `fields`, `sentence`, `importance`. |
| `LinkKind` | A gyrus link kind: `name`, `from`, `to` (empty means any kind). |

## 3. Lookups

| Function | Returns |
|---|---|
| `kinds()`, `kind(name)`, `kind_of_key(key)` | Node kinds; a key's kind, by its prefix. |
| `entity(name)`, `is_entity(name)`, `entity_kinds()` | Entity kinds only. |
| `entity_of_row(wire)` | The entity a Bot row kind is (`BotRowKind::wire()`). |
| `embedded_kinds()`, `embedded_entity_kinds()` | What graph meaning embeds. |
| `events()`, `event(name)`, `event_for_notice(kind, key)` | Event kinds; the event a notice records (the outcome table). |
| `predicates()`, `predicate(name)`, `record_links(kind)` | Predicates; the `(link, object kind, Field)` an entity's records give. |
| `qualities()`, `quality(name)`, `valence(dim, word)` | Dimensions; an ordinal word's sign (−1, 0, +1). |
| `forms()`, `form(name)` | Note, Commitment and Procedure kinds. |
| `links()` | Gyrus link kinds. |
| `sort_of(name)` | The sort of any registered name (a node kind, an event, a predicate, a quality or a form). |
| `names()` | Every name with its sort. |
| `pack()` | The gyrus `Pack`, built from `kinds()` and `links()`. |
| `bucket_key(bucket, at_ms, zone)` | `2026-12-14` (a day), `2026-12-14T09` (an hour), `2026-W51` (a week), on the user's clock. |
| `render(template, fill)` | The sentence, or `None` when any `{name}` has no value. A row is whole or isn't said. |
| `pattern_sentence(kind, count, days, since, fill)` | "… hit its usage limit 7 times on 5 days since 1 Dec". |
| `placeholders(template)`, `times_words(n)` | Helpers. |
| `registry_info()` | The UI part (ts-rs `MemoryRegistryInfo`). It is also written as `ui/src/types/generated/memoryRegistry.ts` (`MEMORY_REGISTRY`), so the UI reads it with no call. |

## 4. Keys

- **The one entity key function:** `entity_key_in(kind, id, &dyn Aliases) -> Option<String>`.
  - It returns the strong key. An id that is an alias of a kind declaring `alias_keys` is read as its strong id.
  - `None` for an unregistered or non-entity kind, or an empty id.
  - It encodes through core's `entity_key`, so an id with a space is hashed (`account:~3f…`), and the node keeps the real id in `props.id`.
- `entity_key(kind, id)` is `entity_key_in` with `NoAliases`.
- `rekey(key, id, &dyn Aliases)` re-reads an existing node's key (an old `account:<folder>` → `account:<Account id>`). For a hashed key, pass `id`, the node's `props.id`.
- **Aliases:**
  - `trait Aliases { fn strong_id(&self, kind, id) -> Option<String> }`;
  - `NoAliases`;
  - `AliasMap::new().with("account", folder, account_id)`. The identity workstream fills it from `subscriptions().folders()`.
- **Memory keys.** Each is built from the subject's entity key, plain when it is a code, hashed otherwise. The parts go in the node's props too.

  | Sort | Function | Key |
  |---|---|---|
  | Event | `event_key(kind, subject_key, at_ms, zone)` | `event:<kind>:<bucket>:<subject>` (one per bucket) |
  | Pattern | `pattern_key(kind, subject_key)` | `pattern:<kind>:<subject>` |
  | State | `state_key(predicate, subject_key, object)` | `state:<predicate>:<subject>:<object>` (a value is compared lower case, single spaces) |
  | Note, Commitment, Procedure | `form_key(form, &[identity…])` | `note:` / `commitment:` / `procedure:` + the form and its normalised identity |

## 5. An example per sort

```rust
use crate::features::ai::world::pack;
let zone = jiff::tz::TimeZone::system();

// Entity: an Account named by a folder, through the aliases.
let aliases = pack::AliasMap::new().with("account", "claude-work", "acct-7");
let work = pack::entity_key_in("account", "claude-work", &aliases)?; // "account:acct-7"

// Event: today's limit hit (repeats today are this node, count += 1).
let hit = pack::event_key("limit_hit", &work, now_ms, &zone)?;
let roles = pack::event("limit_hit")?.roles; // account, session?, project? (0.6)

// Pattern: every limit hit of Work, with its sentence.
let all = pack::pattern_key("limit_hit", &work)?;
let line = pack::pattern_sentence("limit_hit", 7, 5, "1 Dec", |n| (n == "subject").then(|| "Account “Work”".into()));

// State: what only memory knows (live predicates are read, never stored).
let p = pack::predicate("usual_account")?; // Functional, live: false
let usual = pack::state_key("usual_account", &pack::entity_key("project", "p-web")?, &work)?;

// Quality: on a bearer only; its sign for ranking.
let bad = pack::valence("outcome", "bad"); // Some(-1)

// Note / Commitment / Procedure.
let said = pack::form_key("said", &["user:me", "the web project ships on Fridays"])?;
let watch = pack::form_key("watch", &["user:me", "Work passes 80%", "tell me"])?;
let rule = pack::form_key("learned_rule", &["a session stalls", "check its account first"])?;
```

## 6. What this step left for the other workstreams

- **Identity:**
  - fill an `AliasMap` from the folder → Account map and pass it to `entity_key_in` and `rekey` at every write (notices, runway, needs);
  - write `profile` nodes (`name_from` is empty for `profile`, `user`, `topic` and `conversation` today: no resolver reads them);
  - use `dormant_after` and `retire_when`.
- **Events and patterns:** the write path writes `event`/`pattern` nodes keyed above, with `involves` links (props `role`) and `instance_of`. `outcomes::batch` still reinforces entities (0.5.7's model), now reading its table from the event kinds.
- **Consumers:**
  - `graph_meaning::words_of`'s session/pool name split;
  - `questions::LIVE` (done in AJ-E3886: the registry's questions go to every engine; `questions.rs` holds no table);
  - `memory_map::kind_name`;
  - core `screen.rs` `ITEM_KINDS`/`LISTED_SQL` (core can't read the app's registry; pass the kinds in, or query by sort);
  - the UI's `familyOf`/`KIND_WORDS` (read `MEMORY_REGISTRY`).
- **Screen:**
  - retire `listed_when_kept`;
  - rows from `render`/`pattern_sentence`.
- The baseline names each leftover site and the workstream it belongs to.

## 7. Identity, names and lifecycle (AJ-E3883)

Everything below is `world::identity`, `world::sync`, `world::lifecycle` or `world::migrate`.

- **The identity function.** `Identity::load(&storage)` reads the aliases the records hold now: every sign-in folder ever kept, removed ones too, and the Account it was last read as (core `subscriptions().folders_ever()`). Then `identity.key(kind, id)` gives the canonical key of any id a record holds. A notice's, a runway's or a need's folder becomes its Account's key.
  - **Call it for every role of a candidate before you write.** Never call `pack::entity_key` on an id a notice holds.
  - The alias spaces are registry rows (`pack::alias_kinds()`: `folder` names an `account`, is a `profile`, linked `uses_account`).
- **Every world write is made canonical anyway.** `WorldModel::write`/`write_counted` and the one-time linking run `identity::canonical_for(storage, batch)`, so a node, link, merge or outcome keyed `account:<folder>` lands on the Account's node. The folder id and the old key become its gyrus aliases. A write that goes straight to `write_world` is merged into its Account by the next upkeep pass (`migrate::merge_aliased`).
- **Name snapshots.**
  - Every entity node keeps `props.name` and `props.name_as_of` (core `world_names::{NAME_PROP, NAME_AS_OF_PROP}`).
  - The sync (`sync::entities_batch`) writes them from the records on change only. A name the records' guard hid is never kept.
  - The gate carries the stored snapshot into any write of the node that names nothing, so a writer that doesn't know the name never erases it.
  - Read a gone node's name from `props.name`. Never print a kind word in its place.
- **Lifecycle marks** (`lifecycle::{MISSING_SINCE, DORMANT_SINCE, RETIRED_AT}`):
  - **Missing:** stamped when the records stop holding the node.
  - **Retired:** closed (`valid_to`) after the kind's `retire_when`, its name kept. The memories only about it are closed too, except what the user stated.
  - **Dormant:** archived after `dormant_after`, when the kind's list is read up to a cap.
  - The sync clears all three when the node is back.
- **The one-time move** (`migrate::step`, guarded by the app setting `world.identity_v2`):
  1. re-keys and merges the alias-keyed nodes;
  2. clears entity intensity and valence, and rewinds `outcomes::AFTER` to replay the kept notices;
  3. names what is gone from surviving records, or retires it, with `maybe_same` candidates for a name match.
- **Left for the events step (W3):**
  - `outcomes::ends` still keys its roles with `pack::entity_key`. Switch it, and the new write path, to `Identity::key`.
  - The replay after the move reads `outcomes::AFTER`. A new cursor for the event path should be rewound the same way.
