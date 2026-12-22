# #312: cut-off replies and main's full drafts

Development evidence for #312 (plain replies shown whole). The files hold
only the drafts each recorded run wrote (`AIJ_BANK_REQUESTS`), with the
requests left out to save space.

- `bank-0.5.201-*`, `drafts-try1-cut.jsonl`: try 1's code (180f5411b) on
  rows 3, 9, 38, 43 and 63. Every draft says `finish: Stop`, even the ones
  that end mid-sentence ("…is waiting on", "(last time", "can trigger at").
  The Apple helper's native-tools path always answered "stop". Try 2
  (df1dcff2a) reads the output-token count and answers "length" at the
  limit. A cut draft then goes back once with a note.
- `bank-0.5.211-*`, `drafts-main-false.jsonl`: main's code (611827f1c) on
  the eight rows whose try-2 replies gained a false claim (4, 5, 9, 16,
  32, 34, 42, V2). The drafts are main's whole answers, before main's
  4-sentence cut. 22 of the 24 shown replies match main's 0.5.190
  replies word for word. `false-split.md` uses them to tell which of
  try 2's new false claims main's full drafts already held.
