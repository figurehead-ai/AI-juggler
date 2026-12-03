# Evidence manifest — 0.5.5 J20 (lists that can grow)

> The design and inventory: `docs/design/growing-lists.md` (§6 says what is built). Wave 1: the terminal's scrollback, step 0 (the shared windowed list), step 1 (a session's conversation) and the guards. Wave 2: step 2 (Replay), step 4 (Bot's thread) and step 3 (the Home feed). Steps 5 to 11 are not built yet.

| Claim / Req ID | Command / fixture / live step (exact) | Threshold | Observed | Verdict | Commit SHA | Date | Reviewer |
|---|---|---|---|---|---|---|---|
| S9 the terminal keeps at most 10,000 lines; a value saved above it reads as the maximum; the setting says so | `cargo nextest run -p juggler-app --test session_prefs`; `pnpm exec vitest run src/components/session-prefs.test.tsx` | 3/3 and 5/5 pass | `a_scrollback_saved_above_the_maximum_reads_as_the_maximum` (100,000 → 10,000), the 20,000 save refused with "500 to 10000 lines", a terminal given 100,000 keeps 10,000, the hint "at most 10,000" shown | PASS | dce5698c6 | 2026-12-03 | Opus (builder J20) |
| Step 0 a windowed list keeps at most 10 pages, reads a page let go again by its cursor (meeting the kept rows when rows were put in meanwhile), and a refresh never snaps a list scrolled past 200 back | `pnpm exec vitest run src/lib/paged.test.tsx` (`useWindowedPages (J20)`, 3 tests) | pass | 10 pages kept of 15 read, 100 rows let go above, read again by cursor `80`; the gap closed by keyset cursor; 400 rows shown stay 400+ after a refresh (was 200) | PASS | 4f13bd623 | 2026-12-03 | Opus (builder J20) |
| Step 0 the shared list mounts under 200 of 5,000 rows end to end, the view always covered; a focused row 2,000 rows away stays focused | `pnpm exec vitest run src/components/windowed-list.test.tsx` | under 200 at every step | under 80 at every step; focus kept, ↓ goes on | PASS | acae80093 | 2026-12-03 | Opus (builder J20) |
| Step 1 Show earlier is not undone by the next update; a conversation read 12 pages back and down again stays within 10 pages and joins the newest | `pnpm exec vitest run src/lib/conversation-feed-state.test.ts` (`J20 a long conversation's turns`) | pass | 13/13 | PASS | acae80093 | 2026-12-03 | Opus (builder J20) |
| Step 1 a 300-turn conversation (the store's bound) scrolled newest → oldest → newest in the driven panel's list | `pnpm exec vitest run src/pages/session/turn-window.test.tsx` | under 200 mounted, view covered | under 60 at every step | PASS | acae80093 | 2026-12-03 | Opus (builder J20) |
| Step 1 a 2,000-turn conversation scrolled end to end 10 times, before and after (Chromium, preview build) | `cd ui && AJ_LIST_PROOF=1 AJ_LIST_PROOF_LABEL=after AIJ_PW_PORT=4391 pnpm exec playwright test tests/visual/growing-lists.spec.ts` (and `before` on the build before J20); numbers in [conversation-before.json](docs/qa/evidence/0.5.5-J20/conversation-before.json) and [conversation-after.json](docs/qa/evidence/0.5.5-J20/conversation-after.json) | under ~200 turns mounted; heap after scroll 10 within +10 % of scroll 1 | before: 2,000 turns mounted, heap 22.68 → 22.72 MB (every turn kept); after: at most 20 mounted, 300 kept, heap 15.80 → 16.21 MB (+2.6 %); both ends reached every scroll | PASS | 892c52621 | 2026-12-03 | Opus (builder J20) |
| Guards: growing_list_lint and the three ipc_audit checks | `python3 -I scripts/growing_list_lint.py --selftest && python3 -I scripts/growing_list_lint.py`; `python3 scripts/ipc_audit.py --selftest && python3 scripts/ipc_audit.py` | selftests OK, both OK | 37 lists still drawn whole, each listed with its J20 row; 14 own-cursor commands with their release, 13 first-page reads with why, 0 raw limits | PASS | 959516c87 | 2026-12-03 | Opus (builder J20) |
| Step 2 Replay reads an ended session's conversation a page at a time, never the whole transcript in one answer | `cargo nextest run -p juggler-app --test session_lifecycle`; `pnpm exec vitest run src/screens/history.test.tsx` | the answer carries no transcript text; the size and sha256 prove the stored file; 2,000 stored messages keep 30 at first | session_lifecycle: sha256 and size match the file, a page of turns read back; history.test: 30 kept, Show earlier offered, no 16 MB cut; 13/13 | PASS | ed14ba255 | 2026-12-03 | Opus (builder J20) |
| Step 4 Bot's thread keeps at most 200 turns around the reader, 1,000 turns read back and down again | `pnpm exec vitest run src/lib/bot-kept.test.ts src/components/bot` | never more than 200 kept, contiguous, no turn twice; the Bot tests unchanged | 1/1 and 108/108 | PASS | 3113ee59f | 2026-12-03 | Opus (builder J20) |
| Step 3 the Home feed keeps at most 10 pages and draws only the posts around the view | `pnpm exec vitest run src/components/home-feed.test.tsx` | at most 300 posts kept over 12 pages read; under 60 drawn | at most 300 kept, under 60 drawn at every page; 18/18 (31 feed and Home files pass) | PASS | 153b0e925 | 2026-12-03 | Opus (builder J20) |
| 60 fps while scrolling (load gate) | `just load-gate` | p95 frame ≤ 16.7 ms | not measured yet: no conversation sample in `load.spec.ts` | UNPROVEN | — | 2026-12-03 | — |
| WKWebView memory by hand (Activity Monitor, 10 scrolls each list type) | a walk on the reference Mac | stable | not walked yet | UNPROVEN | — | 2026-12-03 | — |

Notes: `turns_kept_at_end` is null in the before file (that build has no such count; it keeps every turn read, here all 2,000). The heap is Chromium's JavaScript heap after two forced collections (CDP), not WKWebView's.

## Binary artifacts

None: the numbers are JSON.

## Redaction checklist (tick before commit)

- [x] No credentials, tokens, or keys in any file here (secret scan ran)
- [x] Paths hashed or generalised where they reveal private layout
- [x] Transcript excerpts scrubbed of personal content (the fixture is invented text)
