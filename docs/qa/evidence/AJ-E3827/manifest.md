# Evidence manifest — AJ-E3827

Task: `docs/tasks/E38-chat.md` AJ-E3827, the research note on getting turn reviews, feed lines, the digest and watches to pass on Apple's model. A note for the maintainer's decision; no code.

The note: [`docs/qa/0.5.4-ai-jobs-note.md`](../../0.5.4-ai-jobs-note.md) (4f64cab9c, Opus, 2026-11-30). It is the second edition. The first, [`docs/qa/0.5.2-ai-jobs-note.md`](../../0.5.2-ai-jobs-note.md) (86f09b2c0, 2026-11-25), is kept as the record the maintainer ruled on (D-149), with a pointer to the new one. The new edition is written after D-153, D-154 and D-157, which turned all four jobs on by default and made the bars targets.

Status: **DONE**. R1 and R2 pass.

| Claim / Req ID | Command / fixture / live step (exact) | Threshold | Observed | Verdict | Commit SHA | Date | Reviewer |
|---|---|---|---|---|---|---|---|
| R1a: today's score and bar, per job | Read the note's §1 table against `AJ-E3709/v5-final.md`, `AJ-E3820/manifest.md`, `AJ-E3831/manifest.md`, `AJ-E3709/v6-results/review-opus.md`, `AJ-E3830/manifest.md`, `AJ-E3709/v13-results/summary.md` | each of the four jobs: its numbers, its bar, when and how measured, its source | All four rows, each figure taken from its source: review 81 % / 14 % as run (v5 r3); feed summary 69.4 % / 18.9 % (v14 re-measure); digest 64.3 % (18 of 28) / 0 of 17 (v6); watches 0 wrong fields, 11 of 38 every field right (v13). §1 adds the 95 % intervals and why a ≤ 1 % bar can't be shown on sets of 37 to 50 | PASS | 4f64cab9c | 2026-11-30 | claude-opus |
| R1b: why each misses | the note §2.1 to §2.4, "Why it misses" | a sourced cause per job | Review: the model's echoes and a code template (v5), fixed in shared code, but the shipped design never measured blind. Feed: the re-measure's 7 criticals by class (4 model status, 1 waiting, 2 test reading), and the three AJ-E3831 levers not built (checked in `features/feed/line.rs` `allowed`). Digest: small set (30 windows against ADR-0036 §3.1's 60), the map step still v6's pick (`features/digest/lines.rs`). Watches: bound by code's verified vocabulary (Apple 11 of 38 = code alone 11 of 38) | PASS | 4f64cab9c | 2026-11-30 | claude-opus |
| R1c: what would close the gap, through the task's six levers | the note §2's lever table and each job's "What would close it" | the real harness, structured output and constrained decoding, few-shot, per-job prompts, smaller tasks and a downloadable model, each placed | Each lever's state across the jobs (in use, spent, or room left). New findings: evidence-before-verdict field order for the feed summary (its shape writes `status` first; Apple's guided-generation and prompting pages); a per-clause status task; Apple's adapter toolkit 26.0.0 is its last and doesn't support macOS 27 (Apple's adapter page, read 2026-11-30), closing D-130's lever 3 for now | PASS | 4f64cab9c | 2026-11-30 | claude-opus |
| R1d: the expected effort | the note §2, "Effort" per job | one estimate per job | review S to M, feed summary M, digest M, watches M, each with what it covers | PASS | 4f64cab9c | 2026-11-30 | claude-opus |
| R1e: a recommendation per job | the note §2, "Recommendation" per job, and §4 | one each, with its reason, and an order | review first (the only shipped design never measured), feed summary second (furthest from its bar; 5 of 7 errors in classes code can rule out), digest third (passing on a small set), watches fourth (safety bar already holds) | PASS | 4f64cab9c | 2026-11-30 | claude-opus |
| R1f: recommended downloads with sizes | the note §3 against `config/remote/models-ledger.json` and `AJ-E3709/models-manifest.md` | every tested model's download size, memory and smallest Mac, and which is recommended | Apple none (125 MB helper); Qwen3 1.7B 1.83 GB (peak 2.56 GB, 8 GB Mac), the one recommended download; Granite 4.1 3B 2.10 GB (2.58 GB), the fast alternative; Nemotron 2.84 GB, Gemma 4 E2B 3.35 GB (16 GB Mac), Qwen3-4B not offered; no new download recommended, with why | PASS | 4f64cab9c | 2026-11-30 | claude-opus |
| R1: a short note per job with all of the above | R1a to R1f | every part | the note covers each part for each of the four jobs | PASS | 4f64cab9c | 2026-11-30 | claude-opus |
| R2: no gating change until the maintainer rules (a D-number) | `git show --stat 4f64cab9c` (two Markdown files under `docs/qa/`); the decision log `docs/review/decision-log.md` D-149, D-153, D-154, D-157 | this task changes no flag, verdict, note or default; every gating change since the first edition carries a D-number | The commit touches only the two notes. Every gating change since the first edition has its D-number: D-149 (the ruling on the first edition), D-153 (watches), D-154 (the feed line), D-157 (all four on by default; bars as targets). The note says it changes nothing and that any change needs a ruling (its opening and §4) | PASS | 4f64cab9c | 2026-11-30 | claude-opus |

## What the note leaves for later (not this task's requirements)

- The four steps of its §4 are the next accuracy rounds' work (`docs/RELEASING.md`, D-157). None needs a decision from the maintainer to proceed.
- Any measurement download beyond the files already approved still needs the maintainer's yes, file by file.

## Redaction checklist (tick before commit)

- [x] No credentials, tokens, or keys in any file here
- [x] Paths hashed or generalised where they reveal private layout (repo-relative paths only)
- [x] Transcript excerpts scrubbed of personal content (none quoted; lab turn ids only)
