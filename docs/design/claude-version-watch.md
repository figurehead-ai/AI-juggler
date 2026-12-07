# Claude version watch

Item 1h (0.5.7). The maintainer asked for a check that keeps watching
Claude versions and tells us, so we can verify a new version and update
AI Juggler. The Claude app updated itself to 18.35363.2 on 2026-12-04 and
nobody noticed. The old desktop scheduled task `claude-version-watch` never
ran, and the D-128 tool-version watch only covered CLI tools on npm.

The watch is `scripts/claude_version_watch.py`. It runs once a day as the
`claude` job of `.github/workflows/tool-versions.yml`. It only reads
version metadata. It never downloads the app, a package or any other
binary, on this Mac or in CI.

## Sources

| Product | Source | What it returns |
|---|---|---|
| Claude app (macOS) | `https://claude.com/docs/cowork/changelog.md` | The public release notes as Markdown (about 370 KB). Each entry starts with a `**v<version>**` line, then the date, then usually a line like `Bundled Claude Code version: <version>.` |
| Claude Code | `https://registry.npmjs.org/@anthropic-ai%2Fclaude-code/latest` | The npm registry's JSON for the latest version. Only `version` is read. |

What the two sources returned on 2026-12-06, version fields only:

```
Claude app (release notes): **v18.35363.2** / 2026-12-04 / Bundled Claude Code version: 2.1.335.
Claude Code (npm latest):   "version": "2.1.337"
```

The release notes' newest entry matched the installed app's own version
(`CFBundleShortVersionString` 18.35363.2 in
`/Applications/Claude.app/Contents/Info.plist`).

## Why not the app's own update feed

We looked for the feed first, read-only. The installed app's `Info.plist`
has no feed key (no Sparkle `SUFeedURL`), and the bundle ships
`Squirrel.framework` (`ElectronSquirrelPreventDowngrades` is set). So the
app updates itself with Squirrel.Mac. Searching the strings in
`Resources/app.asar` (nothing copied, only the URL's shape noted) showed it
sets a JSON feed at:

```
https://<update host>/api/desktop/darwin/<universal|arm64|x64>/squirrel/update?device_id=…&version=…&os_version=…[&channelUuid=…]
```

The update host is `api.anthropic.com`, or `releases.claude.com` when the
app is set to use it. The optional `channelUuid` picks the "latest" or
"staggered" channel.

We asked both hosts once, for metadata only, with downloads capped at
64 KB. Without a device id, both answer HTTP 400
`{"error":{"message":"device_id: Field required","type":"invalid_request_error",…}}`.
The feed needs a per-install device id, and its answer is staged per device.
The watch doesn't make up a device id: that would pose as a real install,
skew the app's staged rollout, and still not give the version everyone
gets. So it uses the public release notes, which are the next-best
source. They name every version the app ships, with its date and the
bundled Claude Code. If the notes ever fall behind the feed, the
verify-formats issue for that version opens a day or so late. The
in-app version and format checks still guard each move.

## What it does

1. It reads both sources. If a source is down or its answer has no version,
   the run shows a warning and opens no issue.
2. A version needs nothing when either of these holds:
   - `crates/juggler-adapters/src/claude_move/known_formats.json` lists it as
     checked (`app.checked` for the app, any entry's `verified_on_code` for
     Claude Code);
   - an issue titled `Claude <app|Code> <version>: verify formats` exists for
     that version or a newer one, open or closed.
3. If an older verify-formats issue for the same product is still open, the
   watch renames it to the new version and adds a comment. At most one stays
   open per product, even though Claude Code ships several times a week.
4. Otherwise it opens a new issue, labelled `claude-version`, with this
   checklist:
   - run `scripts/claude_compat_check.py` on the reference Mac (verdict
     `ok` / `drift` / `unknown_version`);
   - the move live test on lab profiles (aij-test to the Dev lab profile):
     the conversation lands on disk, then Undo;
   - the usage meter: the Claude app still writes
     `plan-usage-history.json`, and the tray-poll gate lines
     (`[plan-usage] config: poll requires tray open within …`,
     `background poll paused: tray not opened recently`) still show in
     `~/Library/Logs/Claude/main*.log`;
   - Claude Code's `/usage` and statusline usage source still refreshes;
   - the shape checks and the fidelity register (the D-128 next step);
   - once verified, add the version to `known_formats.json` and close
     the issue.

The issues are the watch's only state. There is no cache and no new secret.
`GITHUB_TOKEN` is used through the `gh` CLI, and the job has only
`contents: read` and `issues: write`. The D-128 watch
(`scripts/tool_versions.py`) leaves Claude Code to this watch, so no
version gets two issues.

## Dry run

A manual run (workflow_dispatch) is a dry run by default (`dry_run: true`).
Both jobs print the issues they would open instead of opening them. The
D-128 job also keeps its last seen versions unchanged. Scheduled runs are
never dry.

To try it on a Mac (it reads the existing issues only when `--repo` is
given, read-only):

```
python3 scripts/claude_version_watch.py --selftest
python3 scripts/claude_version_watch.py --dry-run [--repo OWNER/NAME]
```

## How it was verified (2026-12-06)

- Read the installed app's `Info.plist` and the update-feed URL's shape from
  the bundle's strings, as described above. Nothing was downloaded or run.
- Asked the feed URL on both hosts: HTTP 400, device id required (JSON,
  185 bytes).
- Fetched the release notes (Markdown) and npm's latest (JSON). The parsed
  versions are in the table above.
- `--selftest` passes on made-up fixtures in
  `scripts/fixtures/claude_version_watch/`: parsing, the manifest, open,
  rename, already seen, already checked, a source that is down, and a
  write that fails.
- `--dry-run` against the live sources printed two issues to open:
  `Claude app 18.35363.2: verify formats` and
  `Claude Code 2.1.337: verify formats`.
