//! The progress note's turns (docs/design/bot-briefings.md §6 step 6,
//! D-196): Bot's one fixed question and the agent's answer are a real
//! turn in the user's session, and that turn must never feed back in.
//!
//! - **The words** ([`question`]) are fixed; only the time is filled.
//!   Every reader tells a note turn by them ([`is_note_request`]): the
//!   transcript readers (`review::turn::ends_in`, the page's
//!   `last_messages::shown_turns`, the search indexes, the quality scan)
//!   drop the request and the answer that follows it.
//! - **The mark** ([`NoteTurns`]): each note we send is recorded by its
//!   id, its session and its time, and stays open from the ask until its
//!   answer (or [`LATE_MAX`]) plus [`GRACE`]. Every reader of live events
//!   (the observation bus, notifications, needs, the session's last
//!   activity, the digest's resume seeding) skips what a session does
//!   while its note turn is open ([`NoteTurns::covers`]).
//! - **Kept** for [`KEEP_MS`] in the app's settings (ids and times only,
//!   never words), so "not asked in the last 3 hours" holds after a
//!   restart.

use std::sync::Mutex;

use serde::{Deserialize, Serialize};

/// What every note request holds (the fixed question's start).
pub const MARK: &str = "AI Juggler asks for your briefing:";

/// How long after its answer a note turn still counts as open (the
/// tool's own turn end and state reports come a moment after the words).
pub const GRACE_MS: i64 = 60_000;

/// How long an unanswered note turn counts as open: a late answer is
/// still kept (for the next report) this long after the ask.
pub const LATE_MAX_MS: i64 = 10 * 60_000;

/// How long a note's mark is kept (ids and times only).
pub const KEEP_MS: i64 = 14 * 24 * 3_600_000;

/// Before the ask, how far back a reader's time still counts as the note
/// turn's (clocks of a transcript and of the app differ a little).
pub const SLACK_MS: i64 = 2_000;

/// The setting the marks are kept under.
pub const STORE_KEY: &str = "report_note_turns";

/// The most marks kept.
const KEPT_MAX: usize = 200;

/// The one fixed question, its time filled ("7:58 PM"). The same words
/// for every app; only the route differs. A session with AI Juggler's
/// connector answers with its `progress_note` tool, so the question names
/// it.
#[must_use]
pub fn question(since: &str) -> String {
    format!(
        "{MARK} in 2\u{2013}3 lines, what's done since {since}, what's left, and anything blocking. \
         Reply only; don't start new work. If you have AI Juggler's progress_note tool, answer with it."
    )
}

/// A request is Bot's note question.
#[must_use]
pub fn is_note_request(text: &str) -> bool {
    text.contains(MARK)
}

/// A transcript's turns without the note turns: a request of ours and the
/// agent's turns that answer it, up to the next request.
#[must_use]
pub fn without_notes(
    turns: Vec<crate::features::conversations::feed::dto::TurnInfo>,
) -> Vec<crate::features::conversations::feed::dto::TurnInfo> {
    let mut in_note = false;
    turns
        .into_iter()
        .filter(|turn| {
            if matches!(turn.speaker.as_str(), "you" | "user") {
                let words: String = turn
                    .blocks
                    .iter()
                    .filter(|b| b.kind == "text")
                    .map(|b| b.text.as_str())
                    .collect();
                if !words.trim().is_empty() {
                    in_note = is_note_request(&words);
                }
            }
            !in_note
        })
        .collect()
}

/// A request's words in one raw transcript line (Claude Code's `user`
/// line, a Codex rollout's user message), when the line is one; `None`
/// for any other line (a tool's result is not a request).
#[must_use]
pub fn request_words(line: &serde_json::Value) -> Option<String> {
    let texts = |content: &serde_json::Value| -> Option<String> {
        match content {
            serde_json::Value::String(text) => Some(text.clone()),
            serde_json::Value::Array(parts) => {
                let words: Vec<&str> = parts
                    .iter()
                    .filter(|p| matches!(p["type"].as_str(), Some("text" | "input_text")))
                    .filter_map(|p| p["text"].as_str())
                    .collect();
                (!words.is_empty()).then(|| words.join(" "))
            }
            _ => None,
        }
    };
    if line["type"] == "user" {
        return texts(&line["message"]["content"]);
    }
    let payload = &line["payload"];
    match payload["type"].as_str() {
        Some("user_message") => payload["message"].as_str().map(str::to_owned),
        Some("message") if payload["role"] == "user" => texts(&payload["content"]),
        _ => None,
    }
}

/// Raw transcript lines read in order, the note turns' lines skipped: a
/// request of ours and every line after it up to the next request.
#[derive(Debug, Default)]
pub struct LineSkip {
    in_note: bool,
}

impl LineSkip {
    /// Whether to skip the raw line `bytes` (cheap: a line is parsed only
    /// when it may hold the question, or inside a note turn).
    pub fn skips(&mut self, bytes: &[u8]) -> bool {
        let may_ask = bytes.windows(MARK.len()).any(|w| w == MARK.as_bytes());
        if !may_ask && !self.in_note {
            return false;
        }
        if let Ok(value) = serde_json::from_slice::<serde_json::Value>(bytes)
            && let Some(words) = request_words(&value)
            && !words.trim().is_empty()
        {
            self.in_note = is_note_request(&words);
        }
        self.in_note
    }

    /// [`Self::skips`] for a line already parsed.
    pub fn skips_value(&mut self, value: &serde_json::Value) -> bool {
        if let Some(words) = request_words(value)
            && !words.trim().is_empty()
        {
            self.in_note = is_note_request(&words);
        }
        self.in_note
    }
}

/// One note we sent.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct NoteTurn {
    /// Its own id.
    pub id: String,
    /// The session, as the report names it (an id or a source key).
    pub session: String,
    /// Its conversation's id in its tool, when known (a desktop app's
    /// session is named by it).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub conversation: Option<String>,
    /// How it was asked: `driven`, `typed` or `connector`.
    pub route: String,
    /// When it was asked, epoch ms.
    pub asked_ms: i64,
    /// When its answer came.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub answered_ms: Option<i64>,
    /// Its session's project, by id.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub project: Option<String>,
    /// The answer (guarded and redacted), held in memory only: the world
    /// model keeps it as the project's `agent-note` fact.
    #[serde(skip)]
    pub answer: Option<String>,
    /// The agent started working instead of answering (§8).
    #[serde(skip)]
    pub worked: bool,
    /// A desktop session's connector was given the question (its wake).
    #[serde(skip)]
    pub woken: bool,
    /// The question's time words ("7:58 PM"), for a connector's wake.
    #[serde(skip)]
    pub since: String,
}

impl NoteTurn {
    /// Until when its turn counts as open.
    #[must_use]
    pub fn until_ms(&self) -> i64 {
        self.answered_ms.map_or(self.asked_ms + LATE_MAX_MS, |at| {
            at.min(self.asked_ms + LATE_MAX_MS)
        }) + GRACE_MS
    }

    /// It is about `key`: its session's key, its desktop id
    /// (`desktop:<conversation>`) or its conversation's id (the key only
    /// addresses the session here, never filters one).
    #[must_use]
    pub fn is_of(&self, key: &str) -> bool {
        if self.session == key {
            return true;
        }
        let conversation = key.strip_prefix("desktop:").unwrap_or(key);
        self.conversation.as_deref() == Some(conversation)
    }
}

/// The notes sent, in memory, kept in the settings.
#[derive(Debug, Default)]
pub struct NoteTurns {
    turns: Mutex<Vec<NoteTurn>>,
    loaded: Mutex<bool>,
}

impl NoteTurns {
    /// Every mark kept.
    #[must_use]
    pub fn all(&self) -> Vec<NoteTurn> {
        self.turns.lock().map(|t| t.clone()).unwrap_or_default()
    }

    /// Records a note sent.
    pub fn mark(&self, turn: NoteTurn) {
        if let Ok(mut turns) = self.turns.lock() {
            let floor = turn.asked_ms - KEEP_MS;
            turns.retain(|t| t.asked_ms >= floor && t.id != turn.id);
            turns.push(turn);
            let over = turns.len().saturating_sub(KEPT_MAX);
            turns.drain(..over);
        }
    }

    /// Records `answer` to `key`'s open note at `at_ms` (`worked`: its
    /// agent started working instead); the note, when one was open.
    pub fn answered(
        &self,
        key: &str,
        at_ms: i64,
        answer: Option<String>,
        worked: bool,
    ) -> Option<NoteTurn> {
        let mut turns = self.turns.lock().ok()?;
        let turn = turns.iter_mut().rev().find(|t| {
            t.is_of(key) && t.answered_ms.is_none() && at_ms <= t.asked_ms + LATE_MAX_MS
        })?;
        turn.answered_ms = Some(at_ms);
        turn.answer = answer;
        turn.worked = worked;
        Some(turn.clone())
    }

    /// Forgets the note `id` (it couldn't be asked).
    pub fn drop_mark(&self, id: &str) {
        if let Ok(mut turns) = self.turns.lock() {
            turns.retain(|t| t.id != id);
        }
    }

    /// The note `id`, as it stands.
    #[must_use]
    pub fn get(&self, id: &str) -> Option<NoteTurn> {
        self.turns.lock().ok()?.iter().find(|t| t.id == id).cloned()
    }

    /// `key`'s answered notes since `since_ms` whose answer is held, newest
    /// first (a late one is told in the next report).
    #[must_use]
    pub fn answers_since(&self, key: &str, since_ms: i64) -> Vec<NoteTurn> {
        let Ok(turns) = self.turns.lock() else {
            return Vec::new();
        };
        let mut out: Vec<NoteTurn> = turns
            .iter()
            .filter(|t| t.is_of(key) && t.answer.is_some())
            .filter(|t| t.answered_ms.is_some_and(|at| at >= since_ms))
            .cloned()
            .collect();
        out.sort_by_key(|t| std::cmp::Reverse(t.answered_ms));
        out
    }

    /// A desktop session's note that its connector hasn't been given yet
    /// (its wake), at `now_ms`.
    #[must_use]
    pub fn wake_due(&self, key: &str, now_ms: i64) -> Option<NoteTurn> {
        self.open_ask(key, now_ms)
            .filter(|t| t.route == "connector" && !t.woken)
    }

    /// The note `id` was given to its session's connector.
    pub fn woke(&self, id: &str) {
        if let Ok(mut turns) = self.turns.lock()
            && let Some(turn) = turns.iter_mut().find(|t| t.id == id)
        {
            turn.woken = true;
        }
    }

    /// What a session did at `at_ms`, as news: `at_ms` itself, or, inside
    /// one of `key`'s note turns, just before its ask (what the session
    /// did before it).
    #[must_use]
    pub fn activity_before(&self, key: &str, at_ms: i64) -> i64 {
        self.turns
            .lock()
            .ok()
            .and_then(|turns| {
                turns
                    .iter()
                    .filter(|t| {
                        t.is_of(key) && at_ms >= t.asked_ms - SLACK_MS && at_ms <= t.until_ms()
                    })
                    .map(|t| t.asked_ms - SLACK_MS - 1)
                    .min()
            })
            .unwrap_or(at_ms)
    }

    /// `key`'s note asked and not answered yet, at `now_ms`.
    #[must_use]
    pub fn open_ask(&self, key: &str, now_ms: i64) -> Option<NoteTurn> {
        self.turns.lock().ok()?.iter().rev().find_map(|t| {
            (t.is_of(key) && t.answered_ms.is_none() && now_ms <= t.asked_ms + LATE_MAX_MS)
                .then(|| t.clone())
        })
    }

    /// Whether `at_ms` falls in one of `key`'s note turns: what the
    /// session did then is the note's, never news.
    #[must_use]
    pub fn covers(&self, key: &str, at_ms: i64) -> bool {
        self.turns.lock().is_ok_and(|turns| {
            turns
                .iter()
                .any(|t| t.is_of(key) && at_ms >= t.asked_ms - SLACK_MS && at_ms <= t.until_ms())
        })
    }

    /// Whether `key`'s note turn is open now.
    #[must_use]
    pub fn quiet_now(&self, key: &str) -> bool {
        self.covers(key, crate::commands::now_millis())
    }

    /// When `key` was last asked, if it was.
    #[must_use]
    pub fn last_asked(&self, key: &str) -> Option<i64> {
        self.turns
            .lock()
            .ok()?
            .iter()
            .filter(|t| t.is_of(key))
            .map(|t| t.asked_ms)
            .max()
    }

    /// The marks kept in `storage`, read once.
    pub fn load(&self, storage: &juggler_core::storage::Storage) {
        let Ok(mut loaded) = self.loaded.lock() else {
            return;
        };
        if *loaded {
            return;
        }
        *loaded = true;
        let kept: Vec<NoteTurn> = storage
            .app_settings()
            .get(STORE_KEY)
            .ok()
            .flatten()
            .and_then(|raw| serde_json::from_str(&raw).ok())
            .unwrap_or_default();
        if let Ok(mut turns) = self.turns.lock() {
            for turn in kept {
                if !turns.iter().any(|t| t.id == turn.id) {
                    turns.push(turn);
                }
            }
            turns.sort_by_key(|t| t.asked_ms);
        }
    }

    /// Keeps the marks in `storage` (ids and times, never words).
    pub fn save(&self, storage: &juggler_core::storage::Storage) {
        let Ok(raw) = serde_json::to_string(&self.all()) else {
            return;
        };
        let _ = storage.app_settings().set(STORE_KEY, &raw);
    }
}

#[cfg(test)]
#[path = "note_turns_tests.rs"]
pub(crate) mod tests;
