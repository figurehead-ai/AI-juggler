# Evidence manifest — AJ-E3879

Task: `docs/tasks/E38-chat.md` AJ-E3879, Bot states its own acts: the
answer tool's structured `did` list, checked against the turn's tool log in
every language; retire `claimed_act`'s word lists (P1, 0.5.10).
Status: **DONE** (2026-12-14, release/0.5.10). The parity run is in
`parity.md`.

| Req | Verdict | Evidence |
|---|---|---|
| R1 | PASS | `agent::protocol::answer_shape_for`: `answer` carries `did`, one to three `{act, record}`. The acts are data (`agent::did::acts`): `none`, every registry tool that drafts or acts (`remember`, `forget`, `draft`, …), then `other`. The documented `{act: none, record: none}` covers a turn with no act; guided output fills every field. Tests `agent::did::tests::the_acts_are_the_registrys_drafting_tools` (the shape offers exactly those acts) and `the_list_is_read_in_any_shape_the_model_writes` (objects, act names, a bare "none"). |
| R2 | PASS | `agent::did::{backed, unbacked}` against the turn's tool log (`Run::tool_log`, the tool steps that ran), held in `answer::check` and per sentence in `partial` (the send-back names the act, `did::told`). Test `agent::did::tests::an_act_is_backed_by_the_same_call_on_the_same_record`. Test `loop_regressions_tests::a_stated_act_stands_only_with_its_call_in_the_log`, in English and German: a stated act with no call is refused; with its call it stands; on another record it is refused; a memory stated kept with no `remember` goes back to keep it. A plain reply, which states no `did`, is still read by 0.5.9's words against the same log (see R4). |
| R3 | PASS | A sentence about Bot's own schedule states no act (`did` none) and is held to the Bot-reports node (`own_schedule`). Tests `a_stated_act_stands_only_with_its_call_in_the_log` ("I create a report every day." / "Ich erstelle jeden Tag einen Bericht." with `did` none stand), `how_often_reports_come_is_kept_as_a_fact` and `a_schedule_claim_against_the_node_never_shows` (the contradicting sentence never shows). |
| R4 | PASS (as conditioned) | The words are retired for every answer that states its acts: `answer` with `did` is never read for words. For a plain reply (Apple's native engine) the parity run failed for a second call that states the reply's acts: 9 false send-backs against 0.5.9's 0, a 9.1 s median turn against 6.7 s, and 7 to 8 of 23 sentences read wrong across three shapes (`parity.md`). By R4's own condition, the words stay there, confirmed against the tool log as in 0.5.9. Apple's prompts and offers are unchanged, so 0.5.9's 0 claimed-act send-backs and 0 claimed acts shown stand. The written lines with no answer tool (feed lines, turn reviews, reports) and the gate's audit still read the words (`acting.rs` doc). |

Quality gates: `cargo nextest run -p juggler-app --lib` (full, after the
rebase onto AJ-E3886); clippy `-p juggler-app --all-targets -D warnings`;
size budget, terminology, plain-words, kinds-as-data lints. The real-model
run on Apple's engine (`real_model_tests` agent and matrix sets, 160
answers) and the helper probes are in `parity.md`.
