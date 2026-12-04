# Visual checks: how a release is checked (from 0.5.5, 2026-12-04)

The maintainer's ruling after 0.5.5 spent most of its time retaking
screenshots: screenshots prove layout, nothing else, and the full gallery
is documentation, not a test. Each kind of check has one place.

| What | Where | When |
|---|---|---|
| Wording ("open", AI labels, testing provenance, model names) | The lints: `testing_provenance_lint.py` (D-168, D-172), the H12 guard `session-count-words.test.ts`, the Apple model-name check in `machine-words.ts` | Every commit (static) |
| Regressions on screens a change touches | Local gate: `scripts/visual_gate.sh`, run on the specs the changed files reach (below), never the whole gallery | Before each commit that changes UI |
| The full visual diff | Happo on the pull request; the maintainer looks at a handful of changed screens on its diff page | Once, on the PR |
| The gallery and its critiques | `visual-sweep.yml` on GitHub (four shards, the whole gallery, including the env-gated Models, breakdown, prefill and Watches families); the maintainer looks at a handful of changed screens; no agent reads images or rewrites critiques (0.5.5: that cost about half a week's usage) | Once per release, after the push |
| Does it work for a person | A short smoke walk on the real app (Sonnet, about 30 minutes) of the areas the release changed; the maintainer's own Nightly use is the real walk | Before the push |

Rules:

- **No local full gallery retakes.** Don't rerun `pnpm visual:capture`
  over the whole gallery on this Mac. A family a change meant to alter
  can be rendered alone to look at it, without committing the captures.
- **Affected specs only, locally.** Specs drive the whole app, so the
  mapping goes changed file → the screens that import it (import graph
  from `ui/src/screens/**`) → the specs that open those screens. Until
  that mapper exists (first item of 0.5.6), pick the specs by hand from
  the screens the diff touches and name them in the commit message.
- **Held images go to the reviewer, not the gallery.** When a change
  needs a look before it is accepted, send just those few images.
- **Assertions, not images.** Agents don't read screenshots. The checks that cost no tokens stay: spec assertions on text, axe, layout shift and rows mounted (they caught 0.5.5's real bugs: Show earlier, "3 sessions are open", the Projects group name, the layout shift).
- **Lints before screenshots.** A wording rule that a screenshot would
  catch belongs in a lint, so it is caught everywhere at once.
- **Gate baselines** (`ui/tests/visual/__baselines__/linux`) still change
  only with a "## Visual baselines" note; the maintainer looks at the
  few that matter (QUALITY.md, AJ-E803).

See QUALITY.md § Visual checks for the core and full-sweep modes.
