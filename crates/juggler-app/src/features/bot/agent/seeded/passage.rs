//! The context's order at the end of the gathering: the records the
//! user pointed at first, then the guide's passage placed by how clearly
//! the guide answers (AJ-E3872, AJ-E3888). Split from `seeded`.

use super::LISTING_LEAD;

/// 0.5.9 (AJ-E3872): the guide's passage, when the smart context carries
/// one, moved up to just below `ready` (none: first), above every other
/// line. A droppable section keeps its first lines: on the 4K row a
/// passage last was dropped for the listings before it, and one first
/// dropped the room line "which account has room" needed.
///
/// 0.5.10 (AJ-E3872 req. 1): the guide's FAQ line with it, right after
/// it (or in its place when no passage came).
pub(crate) fn passage_first(world: &mut Vec<String>, ready: &[String]) {
    let guide = crate::features::bot::tools::guide::is_guide_line;
    let lines: Vec<String> = world.iter().filter(|l| guide(l)).cloned().collect();
    if lines.is_empty() {
        return;
    }
    world.retain(|l| !guide(l));
    let below = world
        .iter()
        .rposition(|l| ready.contains(l))
        .map_or(0, |last| last + 1);
    // 0.5.10 (AJ-E3888, must 46 on Maya's Accounts: "can work move to my
    // other account automatically?" said "account" and "move", so both
    // kinds' full listings came in above the passage, which then gave
    // way for room on the 4K row): a kind's listing above the passage
    // goes just below it; the names are in the room's line too.
    let (listings, kept): (Vec<String>, Vec<String>) = world[..below]
        .iter()
        .cloned()
        .partition(|l| l.starts_with(LISTING_LEAD));
    let after = world.split_off(below);
    *world = kept;
    world.extend(lines);
    world.extend(listings);
    world.extend(after);
}

/// 0.5.10 (AJ-E3888, the memory rows V2 and V5 on this computer's row:
/// Work's Pattern and web's usual Account gave way for room to a feature's
/// node, a listing and the guide above them): the records the user pointed
/// at (on the screen, named, talked about) and what Bot remembers about
/// them go first, in rank (north star §1); the rest keep their order.
fn named_up(world: &mut Vec<String>) {
    let (mut first, rest): (Vec<String>, Vec<String>) =
        world.drain(..).partition(|l| pointed_at(l));
    first.extend(rest);
    *world = first;
}

/// Bot v3 (the control run, rows 1–3 and 42 on the long-running fixture:
/// the memory said 14 things told, 7 reached the request): when Bot's
/// memory topic came in (the question is about the user or Bot's
/// memory), its lines go first, in their own order (every thing told,
/// then what Bot noticed), so the elastic `<context>` cuts other lines
/// for room before any of them.
fn memory_up(world: &mut Vec<String>) {
    let memory = |line: &String| {
        crate::features::bot::about::LABELS
            .iter()
            .any(|label| line.starts_with(&format!("{label} (memory):")))
    };
    let (mut first, rest): (Vec<String>, Vec<String>) = world.drain(..).partition(memory);
    first.extend(rest);
    *world = first;
}

/// Whether a context line is about a record the user pointed at (on the
/// screen, named, talked about), or what Bot remembers about one.
pub(crate) fn pointed_at(line: &str) -> bool {
    const POINTED_AT: [&str; 3] = [
        "(why: on your screen)",
        "(why: named in your question)",
        "(why: talked about)",
    ];
    POINTED_AT.iter().any(|why| line.ends_with(why))
}

impl super::super::Run<'_, '_> {
    /// The passage first when the guide is the question's clear answer
    /// (`clear_answer`, or the question says an FAQ question whole), else
    /// just below the answer-ready facts code read by the question's words
    /// (`ready`, the Accounts' room and the like) and the feature nodes'.
    /// At the end of the gathering, after the vet step, whose questions
    /// name lines by place.
    pub(crate) fn passage_up(&mut self, ready: &[String]) {
        use crate::features::bot::tools::guide::clear_answer;
        use crate::features::bot::tools::guide::faq;
        named_up(&mut self.world);
        memory_up(&mut self.world);
        // 0.5.10 (AJ-E3872 req. 1): a question that says an FAQ question
        // whole is the guide's clearly too.
        let phrase = faq::found(&self.goal.question, self.meaning.as_ref())
            .is_some_and(|(_, by)| by == faq::By::Phrase);
        let clear = clear_answer(&self.goal.question, self.meaning.as_ref()) || phrase;
        if phrase {
            // 0.5.10 (AJ-E3888, must 73 on the real model: "how do I add
            // an account" was answered with the Accounts' list and room,
            // which its word "account" brought in): a question that says
            // an FAQ question whole is about how AI Juggler works, so
            // records only its words or the walk brought in give way;
            // the ones on the screen, named or talked about stay.
            self.world.retain(|l| {
                crate::features::bot::tools::guide::is_guide_line(l)
                    || pointed_at(l)
                    || !(l.contains("[r")
                        || l.starts_with(LISTING_LEAD)
                        || l.starts_with(crate::features::ai::world::questions::LEAD))
            });
        }
        // 0.5.10 (AJ-E3872 req. 3, "the live fact wins"): a feature node's
        // facts and Bot's own lines about this user, read now, stay above
        // the guide's general words too (on a 4K row "is it working or
        // what?" kept the Tasks page and lost "My reports are mostly
        // working").
        let mut ready = ready.to_vec();
        ready.extend(
            self.world
                .iter()
                .filter(|l| {
                    crate::features::bot::features::is_node_line(l)
                        || crate::features::bot::about::LABELS
                            .iter()
                            .any(|label| l.starts_with(label))
                })
                .cloned(),
        );
        passage_first(&mut self.world, if clear { &[] } else { &ready });
    }
}

#[cfg(test)]
mod passage_tests {
    /// Bot's memory topic goes first, in its own order; nothing moves
    /// without it.
    #[test]
    fn the_memory_topic_goes_first() {
        let mut world = vec![
            "session \u{201c}web\u{201d}, running (why: close in meaning)".to_owned(),
            "You told Bot (memory): \u{201c}web is my main project\u{201d}".to_owned(),
            "Bot noticed (memory): Account \u{201c}Team\u{201d} hit its limit".to_owned(),
            "About you, Bot (reports): reports come at 9:00 AM".to_owned(),
        ];
        super::memory_up(&mut world);
        assert!(world[0].starts_with("You told Bot (memory):"), "{world:?}");
        assert!(world[1].starts_with("Bot noticed (memory):"), "{world:?}");
        assert!(world[2].starts_with("session"), "{world:?}");
        let mut plain = vec!["a".to_owned(), "b".to_owned()];
        super::memory_up(&mut plain);
        assert_eq!(plain, ["a", "b"]);
    }

    /// 0.5.9 (AJ-E3872): the passage goes to the top, the rest keep their
    /// order; nothing moves without one.
    #[test]
    fn the_passage_goes_first() {
        let mut world = vec![
            "a fact".to_owned(),
            "another".to_owned(),
            "From the guide, \u{201c}Watches\u{201d} (…): a watch tells you".to_owned(),
        ];
        let mut below = world.clone();
        super::passage_first(&mut world, &[]);
        assert!(world[0].starts_with("From the guide,"));
        assert_eq!(&world[1..], ["a fact", "another"]);
        // Below the answer-ready facts code read for the question.
        super::passage_first(&mut below, &["a fact".to_owned()]);
        assert_eq!(below[0], "a fact");
        assert!(below[1].starts_with("From the guide,"));
        let mut plain = vec!["a".to_owned(), "b".to_owned()];
        super::passage_first(&mut plain, &[]);
        assert_eq!(plain, ["a", "b"]);
    }
}
