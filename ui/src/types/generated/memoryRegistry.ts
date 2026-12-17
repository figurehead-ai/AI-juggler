// Generated from Bot memory's registry (crates/juggler-app/src/features/ai/world/)
// (docs/design/bot-memory-v2.md §4). Do not edit: `cargo test -p juggler-app --lib memory_registry_ts` writes it.

import type { MemoryRegistryInfo } from "./MemoryRegistryInfo";

/** Every kind Bot's memory knows, with its words, family and sort. */
export const MEMORY_REGISTRY: MemoryRegistryInfo = {
  "sorts": [
    {
      "sort": "entity",
      "word": "Thing",
      "listed": false
    },
    {
      "sort": "event",
      "word": "Event",
      "listed": false
    },
    {
      "sort": "pattern",
      "word": "Pattern",
      "listed": true
    },
    {
      "sort": "state",
      "word": "Fact",
      "listed": true
    },
    {
      "sort": "quality",
      "word": "Quality",
      "listed": false
    },
    {
      "sort": "note",
      "word": "You said",
      "listed": true
    },
    {
      "sort": "commitment",
      "word": "Watch",
      "listed": true
    },
    {
      "sort": "procedure",
      "word": "Rule",
      "listed": true
    }
  ],
  "reflection_word": "Bot noticed",
  "reflection": "reflection",
  "kinds": [
    {
      "name": "user",
      "sort": "entity",
      "word": "You",
      "plural": "you",
      "a_word": "You",
      "family": "record"
    },
    {
      "name": "preference",
      "sort": "state",
      "word": "Preference",
      "plural": "preferences",
      "a_word": "A preference",
      "family": "memory"
    },
    {
      "name": "behaviour",
      "sort": "pattern",
      "word": "Habit",
      "plural": "habits",
      "a_word": "A habit",
      "family": "memory"
    },
    {
      "name": "project",
      "sort": "entity",
      "word": "Project",
      "plural": "projects",
      "a_word": "A project",
      "family": "record"
    },
    {
      "name": "task",
      "sort": "entity",
      "word": "Task",
      "plural": "tasks",
      "a_word": "A task",
      "family": "record"
    },
    {
      "name": "app",
      "sort": "entity",
      "word": "App",
      "plural": "Apps",
      "a_word": "An App",
      "family": "record"
    },
    {
      "name": "profile",
      "sort": "entity",
      "word": "Profile",
      "plural": "profiles",
      "a_word": "A profile",
      "family": "record"
    },
    {
      "name": "account",
      "sort": "entity",
      "word": "Account",
      "plural": "Accounts",
      "a_word": "An Account",
      "family": "record"
    },
    {
      "name": "session",
      "sort": "entity",
      "word": "Session",
      "plural": "sessions",
      "a_word": "A session",
      "family": "record"
    },
    {
      "name": "pool",
      "sort": "entity",
      "word": "Pool",
      "plural": "pools",
      "a_word": "A pool",
      "family": "record"
    },
    {
      "name": "memory",
      "sort": "note",
      "word": "Memory",
      "plural": "memories",
      "a_word": "A memory",
      "family": "memory"
    },
    {
      "name": "fact",
      "sort": "state",
      "word": "Fact",
      "plural": "facts",
      "a_word": "A fact",
      "family": "fact"
    },
    {
      "name": "rule",
      "sort": "procedure",
      "word": "Rule",
      "plural": "rules",
      "a_word": "A rule",
      "family": "fact"
    },
    {
      "name": "question",
      "sort": "note",
      "word": "Question",
      "plural": "questions",
      "a_word": "A question",
      "family": "asked"
    },
    {
      "name": "topic",
      "sort": "entity",
      "word": "Topic",
      "plural": "topics",
      "a_word": "A topic of the conversation",
      "family": "asked"
    },
    {
      "name": "conversation",
      "sort": "entity",
      "word": "Conversation",
      "plural": "conversations",
      "a_word": "The conversation",
      "family": "asked"
    },
    {
      "name": "turn_summary",
      "sort": "event",
      "word": "Question",
      "plural": "questions",
      "a_word": "A question",
      "family": "asked"
    },
    {
      "name": "event",
      "sort": "event",
      "word": "Event",
      "plural": "events",
      "a_word": "An event",
      "family": "memory"
    },
    {
      "name": "pattern",
      "sort": "pattern",
      "word": "Pattern",
      "plural": "patterns",
      "a_word": "A pattern",
      "family": "memory"
    },
    {
      "name": "state",
      "sort": "state",
      "word": "Fact",
      "plural": "facts",
      "a_word": "A fact",
      "family": "fact"
    },
    {
      "name": "note",
      "sort": "note",
      "word": "Note",
      "plural": "notes",
      "a_word": "A note",
      "family": "memory"
    },
    {
      "name": "commitment",
      "sort": "commitment",
      "word": "Watch",
      "plural": "watches",
      "a_word": "A watch",
      "family": "memory"
    },
    {
      "name": "procedure",
      "sort": "procedure",
      "word": "Rule",
      "plural": "rules",
      "a_word": "A rule",
      "family": "fact"
    }
  ],
  "events": [
    {
      "name": "limit_hit",
      "subject_kind": "account",
      "bucket": "day"
    },
    {
      "name": "cap_reached",
      "subject_kind": "account",
      "bucket": "day"
    },
    {
      "name": "session_failed",
      "subject_kind": "session",
      "bucket": "day"
    },
    {
      "name": "session_restarted",
      "subject_kind": "session",
      "bucket": "day"
    },
    {
      "name": "session_stuck",
      "subject_kind": "session",
      "bucket": "day"
    },
    {
      "name": "running_low",
      "subject_kind": "account",
      "bucket": "day"
    },
    {
      "name": "pr_merged",
      "subject_kind": "project",
      "bucket": "day"
    },
    {
      "name": "session_finished",
      "subject_kind": "session",
      "bucket": "day"
    },
    {
      "name": "need_raised",
      "subject_kind": "session",
      "bucket": "day"
    },
    {
      "name": "session_ended",
      "subject_kind": "session",
      "bucket": "day"
    },
    {
      "name": "task_closed",
      "subject_kind": "task",
      "bucket": "day"
    },
    {
      "name": "switch_done",
      "subject_kind": "session",
      "bucket": "day"
    },
    {
      "name": "account_added",
      "subject_kind": "account",
      "bucket": "day"
    },
    {
      "name": "sign_in_ended",
      "subject_kind": "account",
      "bucket": "day"
    },
    {
      "name": "usage_crossed",
      "subject_kind": "account",
      "bucket": "day"
    },
    {
      "name": "progress_note",
      "subject_kind": "session",
      "bucket": "day"
    },
    {
      "name": "question_asked",
      "subject_kind": "user",
      "bucket": "day"
    },
    {
      "name": "action_observed",
      "subject_kind": "user",
      "bucket": "day"
    }
  ],
  "predicates": [
    {
      "name": "part_of",
      "sort": "state"
    },
    {
      "name": "runs_in",
      "sort": "state"
    },
    {
      "name": "uses_account",
      "sort": "state"
    },
    {
      "name": "member_of",
      "sort": "state"
    },
    {
      "name": "works_on",
      "sort": "state"
    },
    {
      "name": "profile_of",
      "sort": "state"
    },
    {
      "name": "prefers",
      "sort": "state"
    },
    {
      "name": "usual_account",
      "sort": "state"
    },
    {
      "name": "insight",
      "sort": "state"
    },
    {
      "name": "name_is",
      "sort": "state"
    },
    {
      "name": "language_is",
      "sort": "state"
    },
    {
      "name": "report_pref",
      "sort": "state"
    },
    {
      "name": "feed_leaning",
      "sort": "state"
    }
  ],
  "qualities": [
    {
      "name": "outcome",
      "sort": "quality"
    },
    {
      "name": "severity",
      "sort": "quality"
    },
    {
      "name": "level",
      "sort": "quality"
    },
    {
      "name": "trend",
      "sort": "quality"
    }
  ],
  "forms": [
    {
      "name": "said",
      "sort": "note"
    },
    {
      "name": "alias",
      "sort": "note"
    },
    {
      "name": "matters",
      "sort": "note"
    },
    {
      "name": "watch",
      "sort": "commitment"
    },
    {
      "name": "timing_rule",
      "sort": "procedure"
    },
    {
      "name": "learned_rule",
      "sort": "procedure"
    }
  ]
};
