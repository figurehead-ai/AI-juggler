//! Why an answer wasn't shown ([`Refusal`]): the code its step row
//! carries and what the model is told on its one retry. Split from
//! `answer.rs` by feature (0.5.11, the size budget).

/// Why an answer wasn't shown: a code for the step row, and what the
/// model is told on its one retry.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refusal {
    /// Not the answer's shape.
    Shape,
    /// It cites a handle this run never issued.
    UnknownRef,
    /// It speaks of the user's work and cites nothing.
    WorkWithoutRefs,
    /// It states a time, size or share the facts don't hold.
    Fact,
    /// It holds a secret.
    Secret,
    /// The records' check refused it (its code).
    Check(&'static str),
    /// 0.5.6: a plain reply said a number or a name nothing given holds.
    Ungrounded,
    /// 0.5.6: it said Bot kept or forgot something no `remember` or
    /// `forget` did (the gate: "I kept …" after a refused call).
    Unkept,
    /// 0.5.9 (the coordinator's ruling: a draft is never refused for its
    /// tone): nothing in it was left once its talk of Bot's own steps
    /// (a read, its arguments, an opener) was taken out.
    Hedge,
    /// 0.5.6: it said a count of a kind the rows shown under it don't
    /// hold ("2 blocked tasks" over 3 rows).
    Miscount,
    /// 0.5.7: it claimed an act, done or promised ("I stopped “api”",
    /// "I'll pause it"); Bot only reads ([`crate::features::bot::acting`]).
    Acting,
    /// 0.5.7: it named AI Juggler's internals (a tool, a handle, a field:
    /// `about_bot`, "r3", "(why: …)").
    Internals,
    /// 0.5.7 (class D): it said an Account has room while its fullest
    /// window is 90 % used or more (`super::room`).
    Room,
    /// 0.5.7 (class D): the question names an Account and the answer
    /// spoke of others only.
    OtherAccount,
    /// 0.5.7 (class D, real run: "“Personal Max” has 22% left … with 78%
    /// used" of an Account 22 % used): a share left or used that isn't
    /// the named Account's.
    RoomFigure,
    /// 0.5.7 (class D): room credited to an Account when another has
    /// more, the question naming none.
    RoomNotMost,
    /// 0.5.7 (class E: "I can't directly read the cost", "I don't have
    /// access to that information" of what `records` reads): Bot said it
    /// can't read or reach something.
    Unread,
    /// 0.5.11 (the gate, must 52 and 53: "I cannot directly open the
    /// account"): it said it can't open a record while the context says
    /// the row under the answer opens it.
    Opens,
    /// 0.5.7 (class E, must 27): a German question answered in English.
    Language,
    /// 0.5.7 (must 43 and 44: "whats up with my stuff" asked back "I'm not
    /// sure what you mean by “your stuff”" with nothing read): a draft
    /// that only asks the user what they mean, before any read.
    ReadFirst,
    /// 0.5.7 (P1, must 5: "What needs me?" read the records, then asked
    /// "I'm not sure what you mean — can you say more?"): a draft that
    /// only asks the user what they mean after something was read.
    AskedBack,
    /// 0.5.7 (D-184, the control run, must 11 and 24): a figure or label
    /// said against the line the context gave (`super::read_back`).
    ReadBack,
    /// 0.5.10 (run 8, 14 and 55): a record said to be called a name that
    /// the complete listing of its kind holds for none.
    NotCalled,
    /// 0.5.10 (run 8, 195, 133 and 184): a share used or left, or "out of
    /// usage", said of an Account AI Juggler has no usage reading for.
    NoReading,
    /// 0.5.10 (run 10, 2): no usage reading said of an Account that has
    /// one (a case twin of one that has none).
    HasReading,
    /// 0.5.9 (AJ-E3873, the maintainer's "My name is …" answered with a
    /// count of sessions): a count of records said to a turn that wasn't
    /// about them (one that kept a memory: what the run did, never its
    /// words), with nothing read.
    Unasked,
    /// 0.5.10 (run 9, 227: "You asked to remember something" over an
    /// empty memory): it said the user asked or told Bot to keep
    /// something, and Bot's memory holds nothing they told it.
    NothingTold,
    /// 0.5.10 (run 11): it pushed a setup walk the user paused or skipped.
    WalkPushed,
    /// 0.5.11 (the maintainer: a ~130-word paragraph of facts joined by
    /// "; "): an answer that cites no record runs on ([`runs_on`](crate::features::bot::agent::run_on::runs_on)): too
    /// many words or sentences, or facts strung with "; ". Sent back once
    /// to be reshaped; the redraft ships as it is, whole.
    RunOn,
    /// 0.5.11 (#312): the reply stopped partway at the model's token limit
    /// (`protocol::replied`). Sent back once, whatever its shape; the
    /// redraft ships as it is, whole.
    Cut,
}

impl Refusal {
    /// Its code.
    #[must_use]
    pub const fn code(self) -> &'static str {
        match self {
            Self::Shape => "shape",
            Self::UnknownRef => "unknown_ref",
            Self::WorkWithoutRefs => "work_without_refs",
            Self::Fact => "fact",
            Self::Secret => "secret",
            Self::Check(code) => code,
            Self::Ungrounded => "ungrounded",
            Self::Unkept => "unkept",
            Self::Hedge => "hedge",
            Self::Unasked => "unasked",
            Self::NothingTold => "nothing_told",
            Self::WalkPushed => "walk_pushed",
            Self::RunOn => "run_on",
            Self::Cut => "cut",
            Self::NotCalled => "not_called",
            Self::NoReading => "no_reading",
            Self::HasReading => "has_reading",
            Self::Miscount => "miscount",
            Self::Acting => "acting",
            Self::Internals => "internals",
            Self::Room => "room",
            Self::OtherAccount => "other_account",
            Self::RoomFigure => "room_figure",
            Self::RoomNotMost => "room_not_most",
            Self::Unread => "unread",
            Self::Opens => "opens",
            Self::Language => "language",
            Self::ReadFirst => "read_first",
            Self::AskedBack => "asked_back",
            Self::ReadBack => "read_back",
        }
    }

    /// What the model is told before its one retry.
    #[must_use]
    pub const fn told(self) -> &'static str {
        match self {
            Self::Shape => {
                "Your answer wasn't in the answer's shape: one to three sentences, each with its handles."
            }
            Self::RunOn => {
                "Your answer was hard to read: too long, a long sentence, or facts strung together with \u{201c};\u{201d}. Write it again in at most four short sentences and under 80 words: the answer to the question first, in one short sentence, then up to three facts, one a sentence."
            }
            Self::Cut => {
                "Your answer was too long and stopped partway. Write it again in at most four short sentences and under 80 words: the answer to the question first, in one short sentence, then up to three facts, one a sentence."
            }
            Self::UnknownRef => {
                "Your answer cited a handle no tool gave in this conversation. Cite only handles from the results."
            }
            Self::WorkWithoutRefs => {
                "Your answer spoke of the user's work without citing records. Cite the records, or read them first."
            }
            Self::Fact => {
                "Your answer stated a time, size or share the facts don't hold. Say only what the results say."
            }
            Self::Secret => "Your answer held something that looks like a secret. Leave it out.",
            Self::Check(_) => {
                "Your answer said something the cited records don't hold. Say only what the results say, citing them."
            }
            Self::Ungrounded => {
                "Your reply said a number or a record's name that nothing given here holds. Say only what the context or a tool's result holds, or call a tool to read it first."
            }
            Self::Unkept => {
                "Your answer said you kept or forgot something, but nothing was kept or forgotten in this turn. If the user asked you just now to keep or forget something, call remember (or forget) with their words; otherwise leave that claim out."
            }
            Self::Miscount => {
                "Your answer's count doesn't match the records the result holds. Say the number the result gives, of the kind it gives."
            }
            Self::Hedge => {
                "Your answer only spoke of your own steps (what you read, how you read it). Answer the question itself, in a sentence or two."
            }
            Self::Acting => {
                "Your answer said you did or will do something to the user's records that no tool did in this conversation. Leave out that claim and keep the rest; what you do on your own (your reports, your memory) you may say as you were given it."
            }
            Self::Internals => {
                "Your answer named AI Juggler's internals (a tool, a handle, a field or a state's code). Say it in plain words: a state as the record's own line says it."
            }
            Self::Room => {
                "Your answer said an account has room while 90% or more of its window is used. Say how much is left and when it resets, and which account the room list in <context> puts first."
            }
            Self::OtherAccount => {
                "The question names an account; your answer spoke of another one. Answer about the account the question names."
            }
            Self::RoomNotMost => {
                "Your answer credited an account with room while another has more: say which has the most room, as the room line ranks them."
            }
            Self::RoomFigure => {
                "Your answer gave an account a share left or used that its record doesn't: say what is left and used as the record gives them."
            }
            Self::Unread => {
                "You said you can't read or don't have something you can read, or that there is none of something nothing read in this conversation showed: the lines you were given (this computer's line: its chip, memory and system; the counts; the context) are read already, so answer from them; records reads usage (usage, with an account's handle), spend, settings, status and history; about_bot reads what you remember. Read it, then answer."
            }
            Self::Opens => {
                "You said you can't open it, but the record's row goes under your answer and one click on that row opens its page. Name the record in your answer and say its row opens it."
            }
            Self::Language => "The user asked in German: write the whole answer in German.",
            Self::ReadFirst => {
                "You asked the user what they mean before reading anything. A thanks or a greeting gets a few words back (\u{201c}Anytime.\u{201d}), never a question. Otherwise read what you can first (what needs the user, their sessions), then answer, or ask if the reads don't settle it."
            }
            Self::AskedBack => {
                "You asked the user what they mean, but what you read bears on it: say what it shows in a sentence or two. Ask only about what it leaves open, naming the choices."
            }
            Self::ReadBack => {
                "Your answer said a figure or a label otherwise than the line you were given. Say it as the line does."
            }
            Self::NotCalled => {
                "Your answer said a record is called that name, but the complete list you were given of that kind holds none called so. Say that none of that kind is called that, and nothing found."
            }
            Self::NoReading => {
                "Your answer gave an account a share used or left, or said it is out of usage, but AI Juggler has no usage reading for that account. Say it has no usage reading, as the room line does."
            }
            Self::HasReading => {
                "Your answer said an account has no usage reading, but the room line gives it one. Names that differ only in case are different accounts: say each one's reading as the room line does, in its exact case."
            }
            Self::Unasked => {
                "They didn't ask about their records. Reply to what they said, in a sentence or two, and say no count of their sessions, tasks or Accounts."
            }
            Self::WalkPushed => {
                "The user paused setting AI Juggler up: never bring it up or ask its next step. Answer what they asked, in a sentence or two."
            }
            Self::NothingTold => {
                "Your answer said the user asked or told you to keep something, but your memory holds nothing they told you. Say they haven't told you anything to remember yet, and that saying \u{201c}remember \u{2026}\u{201d} keeps something."
            }
        }
    }
}
