# Task Catalog — All Tasks (generated from epic files, verify with grep)\n| AJ-E2326 | One conversation open in two places is seen and said: both live places shown, a notice with one click to stop ours, and a continued session says where it came from | E23-session-runtime.md | P0 | M | AJ-E2315, AJ-E2317 |

> **Every task about Bot or AI follows [How we make Bot better](../design/bot-strategy.md) (D-203, D-204).** A task that asks for code to check, block or change what Bot answers is done without that part.

| ID | Title | Epic file | Pri | Effort | Depends |
|---|---|---|---|---|---|
| AJ-E101 | ADR-0008 terminology charter and rename freeze | E1-terminology-and-naming.md | P0 | S | — |
| AJ-E102 | Phase A — UI copy sweep to Provider/Account/Instance | E1-terminology-and-naming.md | P0 | M | AJ-E101 |
| AJ-E103 | Phase B1 — Domain aliases ProviderId and ProviderAdapter | E1-terminology-and-naming.md | P0 | M | AJ-E101 |
| AJ-E104 | Phase B2 — Split Instance from Session (InstanceRecord + ConversationId) | E1-terminology-and-naming.md | P0 | L | AJ-E103 |
| AJ-E105 | Profile demotion — Launch settings (UI) and LaunchRecipe (domain) | E1-terminology-and-naming.md | P0 | M | AJ-E104 |
| AJ-E106 | DB schema v5 — provider_id / instances / launch_recipes migration | E1-terminology-and-naming.md | P0 | M | AJ-E105 |
| AJ-E107 | Bridge and generated-types rename (commands + TS) | E1-terminology-and-naming.md | P1 | M | AJ-E106 |
| AJ-E108 | Docs sweep and terminology lint gate | E1-terminology-and-naming.md | P1 | S | AJ-E107 |
| AJ-E201 | Switch Graph domain types and append-only storage | E2-switching-engine.md | P0 | M | none |
| AJ-E202 | Portable context pack v1 — schema, deterministic generation, manifest | E2-switching-engine.md | P0 | M | AJ-E201 |
| AJ-E203 | Per-pair fidelity matrix and capped scoring engine | E2-switching-engine.md | P0 | M | AJ-E202 |
| AJ-E204 | HandoverSupport trait and honest Claude transplant rebuild | E2-switching-engine.md | P0 | L | AJ-E203 |
| AJ-E205 | Switch execution pipeline — freeze, stage, verify, launch, rollback | E2-switching-engine.md | P0 | L | AJ-E204 |
| AJ-E206 | Hybrid door — 1-click for proven switches, wizard for lossy ones (D-03) | E2-switching-engine.md | P0 | M | AJ-E205 |
| AJ-E207 | Switch-back resume+delta and both-progressed divergence (D-05) | E2-switching-engine.md | P0 | L | AJ-E206 |
| AJ-E208 | Pack redaction policy — global default plus per-Provider override (D-14) | E2-switching-engine.md | P0 | M | AJ-E202 |
| AJ-E209 | Beta fidelity badges, explainable ranking, and Switch Graph UI | E2-switching-engine.md | P0 | L | AJ-E203, AJ-E206, AJ-E207 |
| AJ-E210 | Fixture + live validation matrix per Provider pair and beta-exit gate (D-04) | E2-switching-engine.md | P0 | XL | AJ-E204, AJ-E205, AJ-E207, AJ-E209 |
| AJ-E211 | Leave out part of a very large conversation when switching (advanced) | E2-switching-engine.md | P1 | L | AJ-E210 |
| AJ-E212 | Move to account: a Claude → Claude switch moves the whole family | E2-switching-engine.md | P0 | L | AJ-E205 |
| AJ-E213 | The switch picker lists each App with its own sign-in | E2-switching-engine.md | P1 | M | AJ-E212, AJ-E2109 |
| AJ-E301 | Parameterise the wizard by Provider and add the Step-0 install gate | E3-smart-onboarding.md | P0 | M | none |
| AJ-E302 | Widen the scan engine: aliases, cc-switch, installed CLIs, projects, desktop | E3-smart-onboarding.md | P0 | L | AJ-E301 |
| AJ-E303 | Found / Likely / Guessed inference with inline confidence display | E3-smart-onboarding.md | P0 | M | AJ-E302 |
| AJ-E304 | Recommendation engine: one accept-click juggling set | E3-smart-onboarding.md | P0 | M | AJ-E303 |
| AJ-E305 | Flows (a) first install and (b) new project within click budgets | E3-smart-onboarding.md | P0 | L | AJ-E304 |
| AJ-E306 | Flows (c) add Provider, (d) add Account, (e) add Instance | E3-smart-onboarding.md | P0 | L | AJ-E301, AJ-E303 |
| AJ-E307 | Flow (f) import from competitor/manual dirs, provenance and degraded import | E3-smart-onboarding.md | P0 | L | AJ-E302, AJ-E303 |
| AJ-E308 | Login-state taxonomy, auto-detected sign-in queue, and isolation verification | E3-smart-onboarding.md | P0 | L | AJ-E301 |
| AJ-E309 | First-run policy choice (D-14/D-12 hook), expert hatches, and onboarding metrics | E3-smart-onboarding.md | P1 | M | AJ-E305, AJ-E308 |
| AJ-E401 | Enrich the Instance read model (I-01..I-11 data contract) | E4-indicators-and-inspector.md | P0 | L | none |
| AJ-E402 | Render the 11-field indicator row and card variant | E4-indicators-and-inspector.md | P0 | L | AJ-E401 |
| AJ-E403 | Density modes, legend, and the stale-data rule | E4-indicators-and-inspector.md | P1 | M | AJ-E402 |
| AJ-E404 | Needs-me-first sorting, filtering, search, and snooze | E4-indicators-and-inspector.md | P0 | M | AJ-E402,AJ-E403 |
| AJ-E405 | Emit Stuck, WaitingUser, and QuotaBlocked (needs-attention upstream) | E4-indicators-and-inspector.md | P0 | L | AJ-E401 |
| AJ-E406 | Right Inspector shell: 6 tabs x 5 selection types | E4-indicators-and-inspector.md | P0 | L | AJ-E401 |
| AJ-E407 | Inspector content for Instance and Session selections | E4-indicators-and-inspector.md | P0 | L | AJ-E406,AJ-E401 |
| AJ-E408 | Inspector content for Provider, Account, and Project selections | E4-indicators-and-inspector.md | P0 | L | AJ-E406,AJ-E401 |
| AJ-E409 | Quality signals without a score: tokens/min, errors, context, stuck evidence | E4-indicators-and-inspector.md | P0 | L | AJ-E406,AJ-E405 |
| AJ-E410 | Processes tab, resource collector, and orphan (left-behind) contract | E4-indicators-and-inspector.md | P0 | L | AJ-E406,AJ-E401 |
| AJ-E411 | Subscription-expiry warning hook (manual renewal date, D-12) | E4-indicators-and-inspector.md | P1 | M | AJ-E401,AJ-E408 |
| AJ-E412 | Running-model telemetry (what the Instance is actually running) | E4-indicators-and-inspector.md | P1 | M | AJ-E401,AJ-E407 |
| AJ-E413 | Desktop adapter contract — launch and track a windowed harness | E4-indicators-and-inspector.md | P0 | L | AJ-E406 |
| AJ-E414 | Focus Window service — go to that exact instance's window | E4-indicators-and-inspector.md | P0 | M | AJ-E413 |
| AJ-E415 | Desktop live preview — read-only window mirror in the panel | E4-indicators-and-inspector.md | P1 | L | AJ-E413, AJ-E414 |
| AJ-E501 | Persistent spawn ledger with intent-before-spawn | E5-process-ownership-and-cleanup.md | P0 | L | none |
| AJ-E502 | Process-group ownership at spawn (Unix PGID, Windows seam) | E5-process-ownership-and-cleanup.md | P0 | M | AJ-E501 |
| AJ-E503 | ProcessIdentity and fail-closed verify-before-kill | E5-process-ownership-and-cleanup.md | P0 | M | AJ-E501 |
| AJ-E504 | Reconciler loop, orphan detection, and children-map eviction | E5-process-ownership-and-cleanup.md | P0 | L | AJ-E501, AJ-E502, AJ-E503 |
| AJ-E505 | Port occupancy map and leftover inventory data | E5-process-ownership-and-cleanup.md | P0 | M | AJ-E504 |
| AJ-E506 | Cleanup Centre (read-only) and per-Instance Processes view | E5-process-ownership-and-cleanup.md | P0 | L | AJ-E504, AJ-E505 |
| AJ-E507 | Verify-before-kill sheet and manual TERM→KILL ladder | E5-process-ownership-and-cleanup.md | P0 | L | AJ-E503, AJ-E506 |
| AJ-E508 | Cleanup tiers Tier 0-3: notify-only default, per-Account opt-in | E5-process-ownership-and-cleanup.md | P0 | M | AJ-E507, AJ-E509 |
| AJ-E509 | Append-only cleanup audit log (intent before signal) | E5-process-ownership-and-cleanup.md | P0 | M | AJ-E501 |
| AJ-E510 | Juggler-crash recovery: re-adoption with stop control | E5-process-ownership-and-cleanup.md | P0 | L | AJ-E501, AJ-E503, AJ-E504 |
| AJ-E511 | Fleet-shaped ownership: machine identity on every process record | E5-process-ownership-and-cleanup.md | P1 | M | AJ-E501 |
| AJ-E512 | False-kill collateral fixtures, hog alerts, and gate evidence | E5-process-ownership-and-cleanup.md | P0 | M | AJ-E507, AJ-E508, AJ-E510 |
| AJ-E601 | Sanctioned-source proof protocol for Provider billing & renewal data | E6-quota-cost-and-billing-research.md | P0 | M | none |
| AJ-E602 | Claude (Anthropic) billing, quota & renewal-date investigation | E6-quota-cost-and-billing-research.md | P0 | M | AJ-E601 |
| AJ-E603 | OpenAI / Codex billing, quota & renewal-date investigation | E6-quota-cost-and-billing-research.md | P0 | M | AJ-E601 |
| AJ-E604 | ZCode (Z.ai / GLM) billing, credit & renewal-date investigation | E6-quota-cost-and-billing-research.md | P0 | M | AJ-E601 |
| AJ-E605 | Gemini CLI billing, quota & renewal-date investigation | E6-quota-cost-and-billing-research.md | P1 | M | AJ-E601 |
| AJ-E606 | Two-clock quota engine: window maths + subscription clock domain model | E6-quota-cost-and-billing-research.md | P0 | L | AJ-E602, AJ-E603, AJ-E604 |
| AJ-E607 | Ingest pipeline: statusline spool, transcript, rollout & SQLite sources | E6-quota-cost-and-billing-research.md | P0 | L | AJ-E606, AJ-E602, AJ-E603, AJ-E604, AJ-E605 |
| AJ-E608 | Burn-rate forecast: EWMA, time-to-exhaust & confidence inheritance | E6-quota-cost-and-billing-research.md | P0 | M | AJ-E606, AJ-E607 |
| AJ-E609 | Cost ledger: USD pricing, per-model attribution & subscription value | E6-quota-cost-and-billing-research.md | P1 | M | AJ-E606, AJ-E607 |
| AJ-E610 | Quota & expiry display: confidence labels, two-clock indicators, manual renewal entry (D-12) | E6-quota-cost-and-billing-research.md | P0 | L | AJ-E606, AJ-E607, AJ-E608, AJ-E609, AJ-E602, AJ-E603, AJ-E604, AJ-E605 |
| AJ-E611 | Smart destination ranking inputs & quota alerts / reset-queue integration | E6-quota-cost-and-billing-research.md | P1 | M | AJ-E608, AJ-E609, AJ-E610 |
| AJ-E701 | Fleet architecture ADR and threat model | E7-fleet-at-launch.md | P0 | M | none |
| AJ-E702 | Machine identity and pairing trust store | E7-fleet-at-launch.md | P0 | M | AJ-E701 |
| AJ-E703 | Transport and security model (gRPC/mTLS, versioned protobuf) | E7-fleet-at-launch.md | P0 | L | AJ-E701, AJ-E702 |
| AJ-E704 | Discovery and pairing wizard (mDNS + code/QR) | E7-fleet-at-launch.md | P0 | M | AJ-E702, AJ-E703 |
| AJ-E705 | Remote inspector (fleet-shaped right inspector) | E7-fleet-at-launch.md | P0 | L | AJ-E703 |
| AJ-E706 | Cross-machine switching implications | E7-fleet-at-launch.md | P0 | L | AJ-E703, AJ-E705 |
| AJ-E707 | Remote process ownership and cleanup | E7-fleet-at-launch.md | P0 | L | AJ-E703, AJ-E705 |
| AJ-E708 | Offline and conflict behaviour | E7-fleet-at-launch.md | P0 | L | AJ-E703 |
| AJ-E709 | Fleet indicators, permissions, and alert routing | E7-fleet-at-launch.md | P1 | M | AJ-E704, AJ-E705 |
| AJ-E710 | Fleet beta gate, dogfood, and security evidence pack | E7-fleet-at-launch.md | P0 | M | AJ-E702, AJ-E703, AJ-E704, AJ-E705, AJ-E706, AJ-E707, AJ-E708, AJ-E709 |
| AJ-E711 | Remote Focus Window — go to an instance's window on another machine | E7-fleet-at-launch.md | P1 | M | AJ-E705, AJ-E414 |
| AJ-E801 | Evidence store layout and done-proof contract | E8-validation-visual-performance-quality.md | P0 | M | none |
| AJ-E802 | Screenshot harness and states gallery | E8-validation-visual-performance-quality.md | P0 | L | AJ-E801 |
| AJ-E803 | Visual regression thresholds and review workflow | E8-validation-visual-performance-quality.md | P0 | M | AJ-E802 |
| AJ-E804 | Accessibility verification programme | E8-validation-visual-performance-quality.md | P0 | M | AJ-E802 |
| AJ-E805 | Performance budgets and load proof (10 Accounts / 50 Instances) | E8-validation-visual-performance-quality.md | P0 | L | AJ-E801 |
| AJ-E806 | Quality gates and CI enforcement | E8-validation-visual-performance-quality.md | P0 | M | AJ-E801 |
| AJ-E807 | Release sign-off: the Stable approval, recorded with its evidence | E8-validation-visual-performance-quality.md | P0 | M | AJ-E803, AJ-E804, AJ-E805, AJ-E806 |
| AJ-E808 | Provider-pair fidelity validation matrix (operations) | E8-validation-visual-performance-quality.md | P0 | L | AJ-E801 |
| AJ-E809 | Beta dogfood programme | E8-validation-visual-performance-quality.md | P1 | M | AJ-E807, AJ-E808 |
| AJ-E810 | External research evidence standard | E8-validation-visual-performance-quality.md | P1 | S | AJ-E801 |
| AJ-E811 | Full-sweep visual check (D-21) | E8-validation-visual-performance-quality.md | P1 | S | AJ-E802, AJ-E803 |
| AJ-E812 | Idle CPU: the web content's and GPU's brief spikes traced | E8-validation-visual-performance-quality.md | P1 | M | AJ-E805 |
| AJ-E813 | Home draws again only when what it shows changes, not on every This Mac reading | E8-validation-visual-performance-quality.md | P1 | S | AJ-E805 |
| AJ-E814 | Idle CPU measured with the window fully covered | E8-validation-visual-performance-quality.md | P2 | S | AJ-E805 |
| AJ-E815 | The relation counts' speed test measures the work, not the clock | E8-validation-visual-performance-quality.md | P1 | S | AJ-E3102 |
| AJ-E816 | Local Playwright runs match CI: the local-only failures | E8-validation-visual-performance-quality.md | P2 | M | AJ-E805 |
| AJ-E817 | Gate tests measure the work, not the clock: the other wall-clock bounds | E8-validation-visual-performance-quality.md | P1 | M | AJ-E805 |
| AJ-E818 | A live validation route for switches through another service (the `+service` pairs) | E8-validation-visual-performance-quality.md | P2 | M | AJ-E808, AJ-E1601 |
| AJ-E819 | The lab-Mac compatibility run: the adapters' suite on the installed tool versions | E8-validation-visual-performance-quality.md | P1 | M | AJ-E808, AJ-E2022 |
| AJ-E820 | The qa scenario tests read an injected process table, never this Mac's (0.5.9) | E8-validation-visual-performance-quality.md | P1 | M | AJ-E3307, AJ-E2407 |
| AJ-E821 | The walkers' window captures never raise a system dialog on the maintainer's screen (0.5.9) | E8-validation-visual-performance-quality.md | P1 | S | AJ-E3514, AJ-E3013, AJ-E1547 |
| AJ-E822 | History's first page costs a page, and its test measures that against a full read in the same run (0.5.9) | E8-validation-visual-performance-quality.md | P1 | S | AJ-E817 |
| AJ-E823 | Test hooks that switch a privacy gate never ship callable (0.5.9) | E8-validation-visual-performance-quality.md | P1 | S | AJ-E1547 |
| AJ-E824 | Dependabot #276's four held-back UI packages, as a round of their own (0.5.9) | E8-validation-visual-performance-quality.md | P2 | M | AJ-E2007 |
| AJ-E825 | A busy runner can't fail a release at the disk image's last step: hdiutil convert retried on "Resource temporarily unavailable" (0.5.9) | E8-validation-visual-performance-quality.md | P1 | S | AJ-E2028 |
| AJ-E826 | A test shard never runs on a cut-short archive: the nextest archive checked, and fetched again, before the tests | E8-validation-visual-performance-quality.md | P2 | S | AJ-E825 |
| AJ-E827 | The alerts tick never holds the storage lock for a second: the readings are read first, the machines stepped after | E8-validation-visual-performance-quality.md | P2 | S | AJ-E611 |
| AJ-E901 | SPEC §3 domain-model rewrite (Provider/Instance/Switch Graph/ledger) | E9-docs-adrs-and-plan-rewrite.md | P0 | M | — |
| AJ-E902 | SPEC §5 supervisor/ledger + §6 two-clock usage rewrite | E9-docs-adrs-and-plan-rewrite.md | P0 | M | AJ-E901 |
| AJ-E903 | SPEC §7 Switching rewrite (Switch Graph, pack v2, divergence) | E9-docs-adrs-and-plan-rewrite.md | P0 | M | AJ-E901 |
| AJ-E904 | SPEC §9 UX rewrite (Inspector primary, indicators, Cleanup Centre) | E9-docs-adrs-and-plan-rewrite.md | P0 | M | AJ-E901 |
| AJ-E905 | SPEC §11 Fleet rewrite (Fleet at launch) + §12.1 onboarding generalisation | E9-docs-adrs-and-plan-rewrite.md | P0 | M | AJ-E901, AJ-E902 |
| AJ-E906 | PROPOSAL thesis + EPICS resequence rewrite | E9-docs-adrs-and-plan-rewrite.md | P0 | M | AJ-E901, AJ-E902, AJ-E903, AJ-E904, AJ-E905 |
| AJ-E907 | ADR bundle 0008-0013 drafting and acceptance | E9-docs-adrs-and-plan-rewrite.md | P0 | M | AJ-E901 |
| AJ-E908 | README truth fix + beta-exit criteria document | E9-docs-adrs-and-plan-rewrite.md | P1 | S | AJ-E906 |
| AJ-E909 | Provider billing/renewal API research log (Stage-1 record) | E9-docs-adrs-and-plan-rewrite.md | P1 | M | — |
| AJ-E910 | Cross-doc consistency proof and Stage-1 acceptance packet | E9-docs-adrs-and-plan-rewrite.md | P0 | S | AJ-E901, AJ-E902, AJ-E903, AJ-E904, AJ-E905, AJ-E906, AJ-E907, AJ-E908, AJ-E909 |
| AJ-E1001 | Per-Instance identity assertion (wrong-account billing guard) | E10-derived-workflows-and-beta.md | P0 | M | — |
| AJ-E1002 | Git worktree isolation for parallel Instances | E10-derived-workflows-and-beta.md | P0 | L | AJ-E1001 |
| AJ-E1003 | Quota reset queue and parked continuation | E10-derived-workflows-and-beta.md | P1 | M | AJ-E1001 |
| AJ-E1004 | Overnight and unattended run supervision | E10-derived-workflows-and-beta.md | P1 | M | AJ-E1003 |
| AJ-E1005 | Morning triage and multi-project day board | E10-derived-workflows-and-beta.md | P1 | M | AJ-E1004 |
| AJ-E1006 | Pair review and model arbitrage workflows [inferred — falsify first] | E10-derived-workflows-and-beta.md | P2 | M | AJ-E1005 |
| AJ-E1007 | Session lifecycle: search, archive, replay, retention | E10-derived-workflows-and-beta.md | P1 | M | AJ-E1005 |
| AJ-E1008 | Provider outage failover day [inferred — falsify first] | E10-derived-workflows-and-beta.md | P2 | M | AJ-E1006 |
| AJ-E1009 | Backup, restore and machine migration of Juggler's own data | E10-derived-workflows-and-beta.md | P1 | M | AJ-E1007 |
| AJ-E1010 | Updates and release integrity for beta | E10-derived-workflows-and-beta.md | P1 | M | AJ-E1009 |
| AJ-E1011 | Team pack export and colleague handoff | E10-derived-workflows-and-beta.md | P2 | M | AJ-E1007, AJ-E1009 |
| AJ-E1012 | Settings — the policies the user owns (wireframe 26) | E10-derived-workflows-and-beta.md | P1 | M | AJ-E208, AJ-E508, AJ-E610, AJ-E1203 |
| AJ-E1013 | First run, rebuilt on the UX vision (D-25) | E10-derived-workflows-and-beta.md | P0 | M | AJ-E301, AJ-E307, AJ-E308, AJ-E1012 |
| AJ-E1014 | Home and the one rail (D-25) | E10-derived-workflows-and-beta.md | P0 | M | AJ-E1013, AJ-E403, AJ-E404 |
| AJ-E1015 | The screen says "session" (D-25) | E10-derived-workflows-and-beta.md | P1 | S | AJ-E1014 |
| AJ-E1016 | Accounts with runway, a Usage screen that explains itself, the limit decision (D-25) | E10-derived-workflows-and-beta.md | P0 | M | AJ-E1014, AJ-E610, AJ-E1003, AJ-E206 |
| AJ-E1017 | The session view leads with where and what (D-25) | E10-derived-workflows-and-beta.md | P1 | S | AJ-E1014, AJ-E209 |
| AJ-E1018 | 0.0.6 dogfood fixes: the legend, where setups are open, sign-ins on Home | E10-derived-workflows-and-beta.md | P0 | S | AJ-E1013, AJ-E1014 |
| AJ-E1019 | Cleanup in plain words; "tool" on screen instead of "Provider" (D-25) | E10-derived-workflows-and-beta.md | P1 | S | AJ-E506, AJ-E508, AJ-E1015 |
| AJ-E1020 | The rail folds to icons in a narrow window (D-25) | E10-derived-workflows-and-beta.md | P1 | S | AJ-E403, AJ-E1014 |
| AJ-E1021 | Triage and Overview fold into Home (D-25 amendment) | E10-derived-workflows-and-beta.md | P1 | S | AJ-E1005, AJ-E1014 |
| AJ-E1022 | Add account without the old wizard: a fresh account, a folder (D-25) | E10-derived-workflows-and-beta.md | P0 | M | AJ-E1013, AJ-E1016, AJ-E307 |
| AJ-E1023 | Choosing a tool inside Add account (D-25) | E10-derived-workflows-and-beta.md | P1 | S | AJ-E306, AJ-E1022 |
| AJ-E1024 | Use setups where they are; partial bring-in is the user's call (ADR-0018) | E10-derived-workflows-and-beta.md | P0 | M | AJ-E1018, AJ-E307 |
| AJ-E1025 | Plain words in the inspector views; no task codes on screen (D-25) | E10-derived-workflows-and-beta.md | P1 | S | AJ-E407, AJ-E408, AJ-E1019 |
| AJ-E1026 | A running AI Juggler learns of a new version without a restart | E10-derived-workflows-and-beta.md | P1 | S | AJ-E1010 |
| AJ-E1101 | Decision D-19, ADR-0015, doc amendments, the schema copy | E11-usage-statistics.md | P0 | S | — |
| AJ-E1102 | The juggler-stats crate: modes, overrides, counting, local store, the cargo feature | E11-usage-statistics.md | P0 | M | AJ-E1101 |
| AJ-E1103 | Wire the events into the app | E11-usage-statistics.md | P0 | M | AJ-E1102 |
| AJ-E1104 | Weekly assembly, sampling, config, upload and backoff | E11-usage-statistics.md | P0 | M | AJ-E1102 |
| AJ-E1105 | Consent in onboarding and Settings ▸ Privacy | E11-usage-statistics.md | P0 | M | AJ-E1102 |
| AJ-E1106 | Guardrail tests and the public metrics document | E11-usage-statistics.md | P0 | M | AJ-E1103, AJ-E1104, AJ-E1105 |
| AJ-E1107 | Crash reports behind their own setting | E11-usage-statistics.md | P2 | M | AJ-E1105 |
| AJ-E1108 | Puzzle solver and the user agent | E11-usage-statistics.md | P1 | S | AJ-E1104 |
| AJ-E1109 | Personal stats sync | E11-usage-statistics.md | P1 | M | AJ-E1104, AJ-E1202 |
| AJ-E1201 | Decision D-18, ADR-0014, stale-rule updates | E12-optional-account.md | P0 | S | — |
| AJ-E1202 | Account client: link (browser + code), Keychain token, 401/unlink, entitlements cache | E12-optional-account.md | P0 | L | AJ-E1201, AJ-E702 |
| AJ-E1203 | Settings → Account & Cloud, onboarding step, Cloud chips, consent screen | E12-optional-account.md | P0 | L | AJ-E1202 |
| AJ-E1204 | Vault key, recovery code, encrypted backup format | E12-optional-account.md | P0 | M | AJ-E1009 |
| AJ-E1205 | Cloud backup upload, schedule, restore | E12-optional-account.md | P0 | M | AJ-E1202, AJ-E1204 |
| AJ-E1206 | Fleet discovery via account | E12-optional-account.md | P1 | M | AJ-E1202, AJ-E704 |
| AJ-E1207 | Guardrail tests and visual captures | E12-optional-account.md | P0 | M | AJ-E1202, AJ-E1203, AJ-E1205 |
| AJ-E1301 | Codex Provider: discovery, isolated home, launch, sign-in, registration | E13-codex-adapter.md | P0 | M | AJ-E301, AJ-E308 |
| AJ-E1302 | Find and bring in existing Codex setups | E13-codex-adapter.md | P0 | M | AJ-E1301, AJ-E307 |
| AJ-E1303 | Watch Codex sessions: rollout parser, linking, identity | E13-codex-adapter.md | P0 | L | AJ-E1301 |
| AJ-E1304 | Switch with Codex (beta): transplant and cross-Provider replay | E13-codex-adapter.md | P0 | L | AJ-E1303, AJ-E204, AJ-E205 |
| AJ-E1305 | Live validation on real accounts and the docs | E13-codex-adapter.md | P1 | M | AJ-E1304, AJ-E808 |
| AJ-E1306 | Use Codex homes where they are (ADR-0018) | E13-codex-adapter.md | P0 | M | AJ-E1302, AJ-E1024 |
| AJ-E1401 | Machine signals: CPU, memory and pressure, swap, disks in use, power and thermal | E14-machine-health.md | P0 | M | AJ-E410 |
| AJ-E1402 | See the AI tools AI Juggler didn't start (read-only) | E14-machine-health.md | P0 | M | AJ-E1401 |
| AJ-E1403 | The This Mac read model | E14-machine-health.md | P0 | S | AJ-E1401, AJ-E1402 |
| AJ-E1404 | Home: the This Mac panel and heavy sessions under Needs you | E14-machine-health.md | P0 | M | AJ-E1403 |
| AJ-E1405 | The rail notes a heavy session; the session header shows CPU · memory · helpers | E14-machine-health.md | P0 | S | AJ-E1403 |
| AJ-E1406 | Footprints per launch setting, learned from history | E14-machine-health.md | P0 | M | AJ-E1401 |
| AJ-E1407 | The machine launch advisor in New session | E14-machine-health.md | P0 | M | AJ-E1401, AJ-E1406 |
| AJ-E1408 | Runtime overload alerts | E14-machine-health.md | P0 | M | AJ-E1401, AJ-E1403 |
| AJ-E1409 | Recommendations from real data | E14-machine-health.md | P1 | S | AJ-E1406 |
| AJ-E1410 | Budget proof and the M2 resource-manager gate | E14-machine-health.md | P1 | S | AJ-E1401..AJ-E1409 |
| AJ-E1501 | Manage accounts: rename, remove, set default | E15-spec-gaps.md | P0 | M | AJ-E1024 |
| AJ-E1502 | Manage sessions and projects | E15-spec-gaps.md | P0 | M | AJ-E1014 |
| AJ-E1503 | One feedback system: toasts with undo, a quit warning, loading placeholders | E15-spec-gaps.md | P0 | M | — |
| AJ-E1504 | Keys: a cheat sheet, inspector collapse, go-to keys | E15-spec-gaps.md | P1 | S | — |
| AJ-E1505 | Settings the SPEC promised: stuck thresholds, terminal font and scrollback | E15-spec-gaps.md | P1 | S | AJ-E405 |
| AJ-E1506 | Terminal tools | E15-spec-gaps.md | P0 | M | — |
| AJ-E1507 | Rules and MCP sync across tools, with a diff preview | E15-spec-gaps.md | P0 | L | AJ-E202 |
| AJ-E1508 | Copy shared settings into a new account | E15-spec-gaps.md | P1 | M | AJ-E1507, AJ-E1022 |
| AJ-E1509 | Always on: keep working sessions going | E15-spec-gaps.md | P1 | L | AJ-E505, AJ-E1503, AJ-E1505, AJ-E1527 |
| AJ-E1510 | System notifications | E15-spec-gaps.md | P1 | M | AJ-E611, AJ-E1408 |
| AJ-E1511 | Open a context pack in any tool | E15-spec-gaps.md | P1 | M | AJ-E202, AJ-E208 |
| AJ-E1512 | Sessions left and a burn-down chart | E15-spec-gaps.md | P1 | M | AJ-E608 |
| AJ-E1513 | Prepare the pack before quota runs out | E15-spec-gaps.md | P2 | S | AJ-E611, AJ-E205 |
| AJ-E1514 | Budget caps | E15-spec-gaps.md | P2 | M | AJ-E609 |
| AJ-E1515 | Fleet: start a session on another Mac, and usage per machine | E15-spec-gaps.md | P1 | M | AJ-E705 |
| AJ-E1516 | Crash report sender and native crash dumps | E15-spec-gaps.md | P2 | M | AJ-E1107 |
| AJ-E1517 | Export diagnostics | E15-spec-gaps.md | P1 | S | — |
| AJ-E1518 | A trust page and vendor terms on Add account | E15-spec-gaps.md | P1 | S | — |
| AJ-E1519 | Migration guides and importers | E15-spec-gaps.md | P2 | M | AJ-E307 |
| AJ-E1520 | Subtask count and the agent subtask tree | E15-spec-gaps.md | P2 | M | AJ-E401 |
| AJ-E1521 | Robustness: a database busy timeout and an adapter conformance kit | E15-spec-gaps.md | P1 | S | — |
| AJ-E1522 | Quality debt | E15-spec-gaps.md | P1 | M | AJ-E803 |
| AJ-E1523 | North-star metric: weekly juggling loops completed | E15-spec-gaps.md | P2 | S | AJ-E1103 |
| AJ-E1524 | A welcome Home for new installs | E15-spec-gaps.md | P0 | M | AJ-E1014 |
| AJ-E1525 | ToolSpec: tools as data | E15-spec-gaps.md | P0 | M | — |
| AJ-E1526 | Tool and company marks everywhere | E15-spec-gaps.md | P1 | M | AJ-E1525 |
| AJ-E1527 | Make it smoother: the optional permissions on the welcome | E15-spec-gaps.md | P1 | S | AJ-E1524 |
| AJ-E1528 | A This Mac page | E15-spec-gaps.md | P1 | M | AJ-E1403, AJ-E1409 |
| AJ-E1529 | Sessions started outside AI Juggler | E15-spec-gaps.md | P0 | L | AJ-E1531, AJ-E1502 |
| AJ-E1530 | Usage for sessions outside AI Juggler | E15-spec-gaps.md | P0 | M | AJ-E1529 |
| AJ-E1531 | A realistic replica for walks and tests | E15-spec-gaps.md | P0 | M | — |
| AJ-E1532 | Telling projects and sessions apart | E15-spec-gaps.md | P1 | M | AJ-E1529, AJ-E1526 |
| AJ-E1533 | One page model | E15-spec-gaps.md | P0 | L | AJ-E1529 |
| AJ-E1534 | Orientation | E15-spec-gaps.md | P0 | M | AJ-E1533 |
| AJ-E1535 | Plain words and consistency | E15-spec-gaps.md | P0 | M | — |
| AJ-E1536 | History you can scan | E15-spec-gaps.md | P1 | S | AJ-E1533 |
| AJ-E1537 | Context menus and ⋯ menus from one action registry | E15-spec-gaps.md | P1 | M | AJ-E1502, AJ-E1533 |
| AJ-E1538 | Search the words of sessions started outside AI Juggler (opt-in) | E15-spec-gaps.md | P2 | M | AJ-E1536 |
| AJ-E1539 | A live switching lab | E15-spec-gaps.md | P0 | M | AJ-E808 |
| AJ-E1540 | Same-tool switches done right | E15-spec-gaps.md | P0 | M | AJ-E1539 |
| AJ-E1541 | Cross-tool continuity | E15-spec-gaps.md | P0 | L | AJ-E1539 |
| AJ-E1542 | The capability preflight | E15-spec-gaps.md | P0 | L | AJ-E1507 |
| AJ-E1543 | One switch screen | E15-spec-gaps.md | P0 | M | AJ-E1540, AJ-E1541, AJ-E1542 |
| AJ-E1544 | LiveStatsCollector in its own module | E15-spec-gaps.md | P2 | S | AJ-E2011 |
| AJ-E1545 | Welcome leads into a guided setup wizard (find your apps, permissions one card each with live grant detection, keep it running, the tour), and every brand mark is the real app icon | E15-spec-gaps.md | P0 | L | AJ-E1524, AJ-E1527 |
| AJ-E1546 | A guided tour on the real UI, offered once, and short clips for every "What it does for you" card and "How it works" step | E15-spec-gaps.md | P1 | L | AJ-E1545 |
| AJ-E1547 | No system prompt the user wasn't told about first: one registry of every OS prompt, priming in setup, one just-in-time gate every trigger goes through | E15-spec-gaps.md | P0 | L | AJ-E1545, AJ-E3822 |
| AJ-E1548 | The 0.5.0 usability audit's findings, fixed in 0.5.1: one name per thing, no rows nobody can use, every mark and limit said plainly | E15-spec-gaps.md | P1 | M | AJ-E3823 |
| AJ-E1549 | No white flash, ever: the window, the page and every loading boundary paint the theme's base colour from the first frame | E15-spec-gaps.md | P1 | S | none |
| AJ-E1550 | Calm surfaces: separation by tone, never bright borders; a bright line only for focus, hover or real attention (PAT-SURF, app-wide) | E15-spec-gaps.md | P0 | L | none |
| AJ-E1551 | Nothing moves after it appears: every column, header, rail and badge has its place from the first paint (layout shift near zero) | E15-spec-gaps.md | P1 | M | none |
| AJ-E1552 | Nothing loads forever: one loading primitive (loading, ready, empty, error, stale), a deadline on every resource, an empty state wherever there is a skeleton | E15-spec-gaps.md | P0 | M | AJ-E2327 |
| AJ-E1553 | A sign-in finishes itself: AI Juggler sees it succeed, says so, and clears its entry; one that ends early says so and keeps its last lines | E15-spec-gaps.md | P1 | M | AJ-E1545 |
| AJ-E1554 | The rail's rows hold still on hover, and every group says quietly what more there is, one click from it | E15-spec-gaps.md | P1 | M | AJ-E1550, AJ-E2327 |
| AJ-E1555 | Prime only a system prompt that can appear, and every priming sheet says something real | E15-spec-gaps.md | P0 | M | AJ-E1547 |
| AJ-E1556 | No tooltip or tip is clipped, and nothing overlaps one | E15-spec-gaps.md | P1 | S | — |
| AJ-E1557 | The rail is calm: no bullet before a session, a state mark only when there is one, and a subagents icon that reads as helpers | E15-spec-gaps.md | P1 | S | AJ-E1554 |
| AJ-E1558 | Settings, edit and selection pages in rich mode and colour (D-126, PAT-COLOR), audited, fixed and enforced | E15-spec-gaps.md | P0 | L | AJ-E1550 |
| AJ-E1559 | An app's icon never waits for ever: its read has a deadline however the on-screen observer behaves | E15-spec-gaps.md | P2 | S | AJ-E1552 |
| AJ-E1601 | Accounts on a compatible endpoint: OpenCode Go and Kimi on Claude Code and Codex | E16-more-tools.md | P0 | S | AJ-E1521 |
| AJ-E1602 | OpenCode CLI | E16-more-tools.md | P0 | M | AJ-E1521 |
| AJ-E1603 | Kimi Code CLI | E16-more-tools.md | P0 | M | AJ-E1521 |
| AJ-E1604 | Grok Build CLI | E16-more-tools.md | P1 | M | AJ-E1521 |
| AJ-E1605 | ZCode | E16-more-tools.md | P1 | L | AJ-E1521 |
| AJ-E1606 | Kiro CLI | E16-more-tools.md | P1 | M | AJ-E1521 |
| AJ-E1607 | Hermes Agent | E16-more-tools.md | P2 | M | AJ-E1521 |
| AJ-E1608 | Muse (Meta) CLI | E16-more-tools.md | P2 | M | AJ-E1521 |
| AJ-E1609 | Cursor CLI (conditional) | E16-more-tools.md | P2 | L | AJ-E1521 |
| AJ-E1610 | Desktop apps, track-only | E16-more-tools.md | P1 | M | AJ-E413, AJ-E414 |
| AJ-E1611 | Tool update checks | E16-more-tools.md | P1 | S | — |
| AJ-E1612 | Live checks on spare accounts | E16-more-tools.md | P0 | M | AJ-E1601..AJ-E1609 |
| AJ-E1701 | The spike, ADR-0020 and the policy rulings | E17-agent-pools.md | P0 | S | — |
| AJ-E1702 | Pools, the default pool, roles and permissions | E17-agent-pools.md | P0 | M | — |
| AJ-E1703 | Context cards | E17-agent-pools.md | P1 | S | AJ-E1702 |
| AJ-E1704 | The agent bridge, read-only | E17-agent-pools.md | P0 | M | AJ-E1701, AJ-E1702 |
| AJ-E1705 | Pools across your Macs | E17-agent-pools.md | P1 | M | AJ-E1702, AJ-E1801, AJ-E710 |
| AJ-E1801 | Messages and threads | E18-agent-messaging.md | P0 | M | AJ-E1704 |
| AJ-E1802 | Your Inbox and compose | E18-agent-messaging.md | P0 | M | AJ-E1801 |
| AJ-E1803 | Delivery (a click, or allowed by the pool), and the turn note | E18-agent-messaging.md | P0 | S | AJ-E1801 |
| AJ-E1804 | Shared docs | E18-agent-messaging.md | P1 | S | AJ-E1801 |
| AJ-E1805 | The messaging guardrail suite | E18-agent-messaging.md | P0 | S | AJ-E1801..AJ-E1804 |
| AJ-E1901 | Task storage and rules | E19-agent-tasks.md | P0 | M | AJ-E1702 |
| AJ-E1902 | Agent task tools | E19-agent-tasks.md | P0 | S | AJ-E1901, AJ-E1704 |
| AJ-E1903 | The task list and tree in the app | E19-agent-tasks.md | P0 | M | AJ-E1901 |
| AJ-E1904 | Tasks follow sessions and switches | E19-agent-tasks.md | P1 | S | AJ-E1901, AJ-E201 |
| AJ-E1905 | A Claude Code plugin | E19-agent-tasks.md | P2 | S | AJ-E1902 |
| AJ-E1906 | Links to GitHub issues and Linear | E19-agent-tasks.md | P2 | S | AJ-E1901 |
| AJ-E1907 | A task's session starts from a short pointer | E19-agent-tasks.md | P1 | S | AJ-E1902 |
| AJ-E1613 | Antigravity on work plans | E16-more-tools.md | P2 | L | AJ-E1521 |
| AJ-E1614 | Spot a running tool by more than its file name | E16-more-tools.md | P2 | S | AJ-E1602, AJ-E1604 |
| AJ-E1615 | The sign-in surface: each App's own accessible name, the right provider, a fresh state on exit | E16-more-tools.md | P1 | S | AJ-E1612 |
| AJ-E1616 | Muse Code's turns from its session logs, for the feed, the review and the summary | E16-more-tools.md | P1 | M | AJ-E3705 |
| AJ-E1617 | Kimi Code's turns from its wire log | E16-more-tools.md | P2 | M | AJ-E3705, AJ-E1612 |
| AJ-E1618 | Grok Build's turns from its session updates | E16-more-tools.md | P2 | M | AJ-E3705, AJ-E1612 |
| AJ-E1619 | Hermes Agent's turns from its store | E16-more-tools.md | P2 | M | AJ-E3705, AJ-E1612 |
| AJ-E1620 | A store's conversation page follows along, and OpenCode 2.x's turns | E16-more-tools.md | P2 | S | AJ-E3705 |
| AJ-E2001 | Sign and publish separately from the build | E20-engineering-and-security.md | P0 | L | — |
| AJ-E2002 | Agent bridge security design | E20-engineering-and-security.md | P0 | M | — |
| AJ-E2003 | Lock down the webview: command allowlist, capabilities, navigation | E20-engineering-and-security.md | P1 | M | — |
| AJ-E2004 | Review for sensitive paths | E20-engineering-and-security.md | P1 | S | — |
| AJ-E2005 | The Fleet identity key in the Keychain | E20-engineering-and-security.md | P1 | M | — |
| AJ-E2006 | Hostile files: restore and import | E20-engineering-and-security.md | P1 | M | — |
| AJ-E2007 | Supply chain and release evidence | E20-engineering-and-security.md | P2 | M | AJ-E2001 |
| AJ-E2008 | Fuzzing on a schedule | E20-engineering-and-security.md | P2 | M | — |
| AJ-E2009 | Incident readiness: key-compromise runbook, SECURITY.md, security.txt | E20-engineering-and-security.md | P2 | S | AJ-E2001 |
| AJ-E2010 | Process, crypto and listener hygiene | E20-engineering-and-security.md | P3 | M | — |
| AJ-E2011 | The cheap checks: stop the debt growing | E20-engineering-and-security.md | P0 | M | — |
| AJ-E2012 | A UI linter and stricter TypeScript | E20-engineering-and-security.md | P1 | M | — |
| AJ-E2013 | Tracing with redaction | E20-engineering-and-security.md | P1 | M | — |
| AJ-E2014 | Slow commands off the main thread | E20-engineering-and-security.md | P1 | M | AJ-E2011 |
| AJ-E2015 | ARCHITECTURE.md | E20-engineering-and-security.md | P1 | S | — |
| AJ-E2016 | Adapter building blocks and focused traits | E20-engineering-and-security.md | P1 | M | AJ-E1525 |
| AJ-E2017 | Features as modules: split commands.rs and AppState | E20-engineering-and-security.md | P1 | L | AJ-E2011 |
| AJ-E2018 | UI: split bridge.ts, keep preview out of production, a shell registry | E20-engineering-and-security.md | P1 | L | AJ-E2012 |
| AJ-E2019 | Typed command wrappers | E20-engineering-and-security.md | P2 | M | AJ-E2018 |
| AJ-E2020 | Release speed: promote the tested nightly, build CI once, test only what changed | E20-engineering-and-security.md | P1 | L | AJ-E2019 |
| AJ-E2021 | Remote configuration, step 1: the signed envelope and its trust rules | E20-engineering-and-security.md | P0 | L | ADR-0035 |
| AJ-E2022 | Remote configuration, steps 2–3: the compat section, the app's wiring and the Publish config workflow (ADR-0035, D-128 point 3, D-129) | E20-engineering-and-security.md | P0 | L | AJ-E2021 |
| AJ-E2023 | Remote configuration, step 4: flags (remote: OffOnly, OnOff or Rollout) and notices, with their UI through the D-126 Alert (ADR-0035, D-129) | E20-engineering-and-security.md | P1 | M | AJ-E2021 |
| AJ-E2024 | Numbers the window can't hold: a 64-bit value reaches the UI only below 2^53 | E20-engineering-and-security.md | P1 | S | — |
| AJ-E2025 | 0.4.6's deferred architecture findings: turn-end codes into the adapter; an external-terminal session placed by its process | E20-engineering-and-security.md | P1 | M | — |
| AJ-E2026 | Durable commits on macOS: SQLite's full fsync at checkpoints, and on the critical write paths | E20-engineering-and-security.md | P1 | S | — |
| AJ-E2027 | One scheduler for everything time-based (ADR-0039, D-151) | E20-engineering-and-security.md | P0 | XL | ADR-0037, ADR-0036 |
| AJ-E2028 | The DMG step says why hdiutil failed, and retries only the failures known to pass on a second try | E20-engineering-and-security.md | P1 | S | AJ-E2020 |
| AJ-E2101 | Live sessions from the apps' own files | E21-desktop-first.md | P0 | L | — |
| AJ-E2102 | Go to it | E21-desktop-first.md | P0 | M | AJ-E2101 |
| AJ-E2103 | Open first: the rail's order | E21-desktop-first.md | P0 | S | AJ-E2101 |
| AJ-E2104 | Places, rows and the View | E21-desktop-first.md | P0 | L | AJ-E2103 |
| AJ-E2105 | Home: what needs you and your apps | E21-desktop-first.md | P0 | M | AJ-E2104 |
| AJ-E2106 | Menus and ⌘K with icons and an order | E21-desktop-first.md | P0 | M | — |
| AJ-E2107 | Needs you from real signals | E21-desktop-first.md | P0 | M | AJ-E2101 |
| AJ-E2108 | The session page: where it runs and its last messages | E21-desktop-first.md | P0 | M | AJ-E2102 |
| AJ-E2109 | Accounts are subscriptions; profiles sit under them | E21-desktop-first.md | P0 | M | — |
| AJ-E2110 | Settings panes, docs and the Privacy page | E21-desktop-first.md | P0 | M | AJ-E2101..AJ-E2109 |
| AJ-E2111 | Open starts an app or profile that isn't running | E21-desktop-first.md | P0 | M | AJ-E2104, AJ-E2105 |
| AJ-E2112 | Keep alive per app and profile | E21-desktop-first.md | P0 | M | AJ-E2111 |
| AJ-E2113 | An ended session files under the App whose own list shows it; a running one where it runs | E21-desktop-first.md | P1 | M | ADR-0032, D-102 |
| AJ-E2114 | Every page with a side column can hide or show it, remembered per page type; a narrow page collapses it instead of stacking it | E21-desktop-first.md | P1 | M | AJ-E2104 |
| AJ-E2201 | The readability scale as tokens | E22-visual-usage.md | P0 | S | — |
| AJ-E2202 | A hand-built chart kit | E22-visual-usage.md | P0 | M | AJ-E2201 |
| AJ-E2203 | The usage history's summaries | E22-visual-usage.md | P0 | L | — |
| AJ-E2204 | Usage, a dashboard | E22-visual-usage.md | P0 | L | AJ-E2202, AJ-E2203 |
| AJ-E2205 | A project's page, visual | E22-visual-usage.md | P0 | M | AJ-E2202, AJ-E2203 |
| AJ-E2206 | A profile's page and the account cards | E22-visual-usage.md | P0 | M | AJ-E2202, AJ-E2203 |
| AJ-E2207 | A session's usage | E22-visual-usage.md | P1 | S | AJ-E2202, AJ-E2203 |
| AJ-E2301 | The runtime lab on real tools | E23-session-runtime.md | P0 | S | — |
| AJ-E2302 | The runtime contract | E23-session-runtime.md | P0 | M | — |
| AJ-E2303 | Codex through app-server, by default | E23-session-runtime.md | P0 | L | AJ-E2302 |
| AJ-E2304 | Open in terminal, and Start in terminal | E23-session-runtime.md | P0 | S | AJ-E2303 |
| AJ-E2305 | Switching and hand-over across runtimes | E23-session-runtime.md | P0 | M | AJ-E2303 |
| AJ-E2310 | Driven sessions come back after AI Juggler restarts | E23-session-runtime.md | P0 | M | AJ-E2303, AJ-E2308 |
| AJ-E2311 | 0.4.6's deferred session findings (hand-over rows, New session order, Stop toast, switch dialog, recovery limits, usage readings) | E23-session-runtime.md | P1 | L | AJ-E2310 |
| AJ-E2312 | 0.4.8's walk findings (limits after a reset, the Parked card, time words, Bring in, New session, the pool wizard's pick, This Mac's room, the bell's scroll, lab tools) | E23-session-runtime.md | P1 | L | AJ-E2311 |
| AJ-E2313 | A hooked session whose turn hangs is said "may be stuck", without false alarms on long thinking | E23-session-runtime.md | P1 | M | AJ-E2312 |
| AJ-E2314 | 0.5.0's walks: the later findings, in the 0.5.1 rebuild before beta | E23-session-runtime.md | P2 | M | AJ-E2312 |
| AJ-E2315 | Move to account counts only the moving profile's own processes: a wrapper is its by the program it runs, never by a flag's path; one shared ownership module every site uses | E23-session-runtime.md | P0 | M | AJ-E2312 |
| AJ-E2316 | The rail's gallery captures wait for the rail to be still | E23-session-runtime.md | P2 | S | AJ-E2314 |
| AJ-E2317 | Move picks the source by the conversation's holder and the target by the App the user picked, never by account | E23-session-runtime.md | P0 | S | AJ-E2315 |
| AJ-E2318 | Move waits only on real writers and the profiles' main processes, decides before it disrupts, and quits in parallel | E23-session-runtime.md | P0 | M | AJ-E2315 |
| AJ-E2319 | Move's refusals are typed (transient, needs you, setup, bug), name what holds the files and carry the move id; Retry only for transient | E23-session-runtime.md | P0 | S | AJ-E2318 |
| AJ-E2320 | One shared, persistent hold marker every AI Juggler honours, and a move never quits AI Juggler's own parents | E23-session-runtime.md | P0 | S | AJ-E2315 |
| AJ-E2321 | A move survives a crash: startup recovery before keep alive, and a Moves door to undo or finish each move by id | E23-session-runtime.md | P0 | M | AJ-E2320 |
| AJ-E2322 | Move says "opened" only when the conversation is open, and keeps a timeline of every phase | E23-session-runtime.md | P1 | S | AJ-E2318 |
| AJ-E2323 | The switch's verification matrix: every ownership shape as a fixture in CI, and the real cases walked in lab PL1 | E23-session-runtime.md | P0 | M | AJ-E2315 |
| AJ-E2324 | Move's speed: event-driven waits, an open-file write guard and half the reads | E23-session-runtime.md | P2 | M | AJ-E2322 |
| AJ-E2325 | Move backups clean themselves up: refused attempts at once, committed moves after a chosen time, sizes that say what deleting frees | E23-session-runtime.md | P0 | M | AJ-E2321 |
| AJ-E2326 | A refused move leaves the conversation where it was, never in a terminal here: every start path honours a move's hold, the source reopens it, and two live places are seen and said | E23-session-runtime.md | P0 | M | AJ-E2315, AJ-E2317, AJ-E2320 |
| AJ-E2327 | Add on a running desktop profile brings in its Claude Code folder by evidence, so its sessions show at once; the rail keeps its place and never contradicts itself | E23-session-runtime.md | P0 | M | AJ-E2315 |
| AJ-E2328 | A move carries the worktree's ownership: the Claude app's worktree lease, its cleanup sightings, the side-session notes and the permission paths move with the conversation; a health check finds and repairs sessions already split | E23-session-runtime.md | P0 | L | AJ-E2315, AJ-E2317 |
| AJ-E2329 | A move to another account turns off the moved conversation's Artifact comment replies, and says what stays behind | E23-session-runtime.md | P1 | M | AJ-E2328 |
| AJ-E2330 | A worktree whose lease the Claude app released no longer stops a move | E23-session-runtime.md | P1 | S | AJ-E2328 |
| AJ-E2306 | Claude terminal sessions with hooks and the status line | E23-session-runtime.md | P0 | M | AJ-E2302 |
| AJ-E2307 | Answers from Needs you and the session page | E23-session-runtime.md | P0 | M | AJ-E2303 |
| AJ-E2308 | Run without a terminal: answer from AI Juggler (Beta) | E23-session-runtime.md | P1 | L | AJ-E2302, AJ-E2307 |
| AJ-E2309 | Docs, Privacy and terms lines, evidence | E23-session-runtime.md | P0 | S | AJ-E2303, AJ-E2306, AJ-E2308 |
| AJ-E2401 | The process graph: one model of apps, sessions and processes | E24-processes.md | P0 | L | — |
| AJ-E2402 | Sightings of other apps' sessions' processes (D-41a) | E24-processes.md | P0 | M | AJ-E2401 |
| AJ-E2403 | The user's stop of another app's leftover (D-41b) | E24-processes.md | P0 | M | AJ-E2402 |
| AJ-E2404 | The Processes page | E24-processes.md | P0 | XL | AJ-E2401, AJ-E2403 |
| AJ-E2405 | Automatic rules shown, previewed and told | E24-processes.md | P1 | M | AJ-E2401 |
| AJ-E2407 | One source: the session tab, Cleanup and This Mac on the graph | E24-processes.md | P0 | M | AJ-E2401, AJ-E2404 |
| AJ-E2406 | Privacy lines, guide, and the processes lab | E24-processes.md | P0 | S | AJ-E2402, AJ-E2403, AJ-E2404 |
| AJ-E2501 | The one notification model | E25-notifications-and-user-menu.md | P0 | L | AJ-E1510, AJ-E611 |
| AJ-E2502 | One count: the bell, the app badge, Needs you | E25-notifications-and-user-menu.md | P0 | M | AJ-E2501 |
| AJ-E2503 | The notification centre | E25-notifications-and-user-menu.md | P0 | L | AJ-E2501 |
| AJ-E2504 | §2 Banner, the alert banners, and the offline banner | E25-notifications-and-user-menu.md | P0 | M | AJ-E2501 |
| AJ-E2505 | §2 Toast | E25-notifications-and-user-menu.md | P0 | S | AJ-E1503 |
| AJ-E2506 | The menu-bar item (§4.17) | E25-notifications-and-user-menu.md | P1 | M | AJ-E2501 |
| AJ-E2507 | Your menu (the avatar) | E25-notifications-and-user-menu.md | P0 | M | AJ-E1203 |
| AJ-E2601 | The Windows bring-up's decisions | E26-windows-release.md | P0 | S | — |
| AJ-E2602 | CI that runs the tests on Windows, not only compiles them | E26-windows-release.md | P0 | M | — |
| AJ-E2603 | The Windows lab: a throwaway user, read-only, the open questions answered | E26-windows-release.md | P0 | M | — |
| AJ-E2604 | Where things live: one home, one app-data folder, each tool's home | E26-windows-release.md | P0 | M | AJ-E2601 |
| AJ-E2605 | Programs by name on Windows: `.exe`, `.cmd`, case and separators | E26-windows-release.md | P0 | M | AJ-E2602 |
| AJ-E2606 | Stopping a whole tree on Windows: Job Objects | E26-windows-release.md | P0 | L | AJ-E2602 |
| AJ-E2607 | Finding and starting tools on Windows: the environment, shims, ConPTY and git | E26-windows-release.md | P0 | M | AJ-E2603, AJ-E2605 |
| AJ-E2608 | Private files and local connections on Windows: owner-only ACLs and named pipes | E26-windows-release.md | P0 | L | AJ-E2602 |
| AJ-E2609 | Sign-in secrets in Windows Credential Manager | E26-windows-release.md | P0 | M | AJ-E2604 |
| AJ-E2610 | Each tool's files on Windows | E26-windows-release.md | P0 | M | AJ-E2603, AJ-E2604, AJ-E2607 |
| AJ-E2611 | Desktop apps, Go to it, and open or reveal on Windows | E26-windows-release.md | P1 | L | AJ-E2603, AJ-E2605 |
| AJ-E2612 | System integration on Windows: notifications, the taskbar, open at login, keep awake, machine signals and ports | E26-windows-release.md | P1 | L | AJ-E2604; live part AJ-E2614 |
| AJ-E2613 | Looks and reads like Windows: window chrome, icons, the Recycle Bin, words and keys | E26-windows-release.md | P0 | L | — |
| AJ-E2614 | The Windows installer, signing and updates | E26-windows-release.md | P0 | L | AJ-E2601, AJ-E2604 |
| AJ-E2615 | Windows' dedicated first release (its first Beta) | E26-windows-release.md | P0 | M | AJ-E2602, AJ-E2603, AJ-E2604, AJ-E2605, AJ-E2606, AJ-E2607, AJ-E2608, AJ-E2609, AJ-E2610, AJ-E2611, AJ-E2612, AJ-E2613, AJ-E2614 |
| AJ-E2616 | Windows in every release: the shared flow and every shipped OS | E26-windows-release.md | P0 | M | AJ-E2615 |
| AJ-E2617 | Windows builds warning-free: the Unix-only code behind its seam | E26-windows-release.md | P2 | S | AJ-E2602 |
| AJ-E2701 | The Linux bring-up's decisions | E27-linux-release.md | P0 | S | — |
| AJ-E2702 | CI that proves Linux as a desktop app | E27-linux-release.md | P0 | M | — |
| AJ-E2703 | The Linux lab: a throwaway user, read-only, the open questions answered | E27-linux-release.md | P0 | M | — |
| AJ-E2704 | Where things live on Linux: the XDG folders | E27-linux-release.md | P1 | S | AJ-E2604 |
| AJ-E2705 | Processes on Linux: names, `/proc`, reapers and stopping escaped children | E27-linux-release.md | P0 | M | AJ-E2605 |
| AJ-E2706 | Finding and starting tools on Linux | E27-linux-release.md | P0 | S | AJ-E2607 |
| AJ-E2707 | Private files and local connections on Linux, packaged | E27-linux-release.md | P1 | S | AJ-E2703 |
| AJ-E2708 | Sign-in secrets in the Secret Service | E27-linux-release.md | P0 | M | AJ-E2609 |
| AJ-E2709 | Each tool's files on Linux | E27-linux-release.md | P0 | S | AJ-E2703, AJ-E2704 |
| AJ-E2710 | Desktop apps, Go to it, open files and reveal on Linux | E27-linux-release.md | P1 | L | AJ-E2611, AJ-E2703 |
| AJ-E2711 | System integration on Linux: notifications, the tray, open at login, keep awake, machine signals and ports | E27-linux-release.md | P1 | L | AJ-E2703, AJ-E2704 |
| AJ-E2712 | Looks and reads like Linux: window chrome, icons, the Trash, words and keys | E27-linux-release.md | P0 | M | AJ-E2613 |
| AJ-E2713 | Linux packages, signing and updates | E27-linux-release.md | P0 | L | AJ-E2701, AJ-E2614 |
| AJ-E2714 | Linux's dedicated first release (its first Beta) | E27-linux-release.md | P0 | M | AJ-E2702, AJ-E2703, AJ-E2704, AJ-E2705, AJ-E2706, AJ-E2707, AJ-E2708, AJ-E2709, AJ-E2710, AJ-E2711, AJ-E2712, AJ-E2713 |
| AJ-E2715 | Linux in every release: the shared flow and every shipped OS | E27-linux-release.md | P0 | M | AJ-E2714 |
| AJ-E2801 | Shared controls: choice line, checkbox, radio and picker | E28-finding-your-way.md | P0 | M | — |
| AJ-E2802 | The rail's grouping switch and a real View menu | E28-finding-your-way.md | P0 | M | AJ-E2801 |
| AJ-E2803 | The header: Home · Projects · Pools · Tasks · Accounts · Usage · History | E28-finding-your-way.md | P0 | S | — |
| AJ-E2804 | The Projects screen | E28-finding-your-way.md | P0 | M | AJ-E2803 |
| AJ-E2805 | The project page: Overview · Sessions · Tasks · Pool · Subagents · Usage · History | E28-finding-your-way.md | P0 | M | AJ-E2803, AJ-E2804 |
| AJ-E2806 | The Tasks screen: a board and the plan across every project | E28-finding-your-way.md | P0 | M | AJ-E2801, AJ-E2803 |
| AJ-E2807 | The Pools screen | E28-finding-your-way.md | P0 | S | AJ-E2803 |
| AJ-E2808 | The pool canvas: nodes, edges, alerts, edit in place, an inspector and a remembered layout | E28-finding-your-way.md | P0 | XL | AJ-E2801, AJ-E2807 |
| AJ-E2809 | A subagent index and the adapter contract for subagent details | E28-finding-your-way.md | P0 | L | — |
| AJ-E2810 | The Subagents tab: running, failed and cost first, grouped by the message that started them, with tree lines | E28-finding-your-way.md | P0 | L | AJ-E2801, AJ-E2809 |
| AJ-E2811 | A subagent's detail: its prompt, result, work, usage and processes | E28-finding-your-way.md | P0 | M | AJ-E2809, AJ-E2810 |
| AJ-E2812 | Cross-links: the session's Usage and Processes, and the project's subagents | E28-finding-your-way.md | P1 | S | AJ-E2809, AJ-E2811 |
| AJ-E2813 | The sweep's smaller fixes | E28-finding-your-way.md | P1 | S | AJ-E2801 |
| AJ-E2814 | The design-quality review: a critique beside every new or changed screen, and every popover captured | E28-finding-your-way.md | P0 | S | — |
| AJ-E2901 | The command palette: commands with nothing selected, accounts and apps, recents, fuzzy match, a preview, a real dialog | E29-trust-and-the-finished-basics.md | P0 | L | AJ-E2801 |
| AJ-E2902 | Cost you can act on: per finished task, wasted spend, a weekly review, top project per account, dated prices | E29-trust-and-the-finished-basics.md | P0 | L | AJ-E2801 |
| AJ-E2903 | Quality per account: errors and retries, stuck episodes, context at finish, tokens per finished task | E29-trust-and-the-finished-basics.md | P1 | M | AJ-E2902 |
| AJ-E2904 | Notifications tuned to you: a waiting threshold, quota warnings at 80 and 95 %, Send test | E29-trust-and-the-finished-basics.md | P1 | M | AJ-E2801 |
| AJ-E2905 | Settings you can search, and shortcuts you can rebind with a conflict check and reset | E29-trust-and-the-finished-basics.md | P1 | L | AJ-E2801 |
| AJ-E2906 | First run shows its confidence: Found, Likely, Guessed, where each came from, and Look again at any time | E29-trust-and-the-finished-basics.md | P0 | M | AJ-E2801 |
| AJ-E2907 | A confirm before deleting launch settings, and no delete while they're in use | E29-trust-and-the-finished-basics.md | P0 | S | — |
| AJ-E2908 | An ended session's page: Resume, Archive, Replay and Copy ID | E29-trust-and-the-finished-basics.md | P1 | M | — |
| AJ-E2909 | A keyboard-operable rail splitter | E29-trust-and-the-finished-basics.md | P0 | S | — |
| AJ-E2910 | Home: filter chips, the r / h / s / e keys, and Mark all finished as reviewed | E29-trust-and-the-finished-basics.md | P1 | M | AJ-E2801 |
| AJ-E2911 | Report a bug: what goes, shown first, from Help, Settings and every failure | E29-trust-and-the-finished-basics.md | P0 | M | AJ-E1517 |
| AJ-E2912 | Debug mode: a detailed local log of switches and launches | E29-trust-and-the-finished-basics.md | P0 | M | AJ-E2911 |
| AJ-E3001 | Pools from real use: research, the model and a proposal for review | E30-pools-redesign.md | P0 | L | — |
| AJ-E3002 | Labs: talk enforced per session, Claude's own channel, OpenCode and Grok tools per launch | E30-pools-redesign.md | P0 | M | AJ-E3001 |
| AJ-E3003 | The pool model stored: scope, member kinds, several pools, levels per member, pair rules, sealed, and today's pools moved | E30-pools-redesign.md | P0 | L | AJ-E3202, AJ-E3002 |
| AJ-E3004 | Membership resolved: who is in which pool, how, and with what role and level | E30-pools-redesign.md | P0 | L | AJ-E3003 |
| AJ-E3005 | Roles, levels and talk enforced: Reviewer, per-member level, allowed / ask first / blocked, sealed | E30-pools-redesign.md | P0 | L | AJ-E3004, AJ-E3002 |
| AJ-E3006 | Sessions other apps run, as Watched members, and Continue in AI Juggler | E30-pools-redesign.md | P0 | M | AJ-E3004 |
| AJ-E3007 | New pool opens a wizard: templates, where and who from what exists, roles and talk, a review in sentences | E30-pools-redesign.md | P0 | L | AJ-E3005, AJ-E3105 |
| AJ-E3008 | Set up by hand: the canvas that teaches, member group nodes, the add palette with reasons, an edge's rule | E30-pools-redesign.md | P0 | L | AJ-E3005 |
| AJ-E3009 | Pools fit everything else: the switch check, notices, mutes, the Tasks filter, usage per pool | E30-pools-redesign.md | P1 | M | AJ-E3005 |
| AJ-E3010 | A line's own talk rule set before its first message, from the member | E30-pools-redesign.md | P2 | S | AJ-E3008 |
| AJ-E3011 | Pool setup a newcomer understands: a flow in order, every choice said in plain words for whom it applies | E30-pools-redesign.md | P0 | L | AJ-E3007, AJ-E3008 |
| AJ-E3012 | The canvas's selection: one clear treatment, and the inspector always titled by what is selected | E30-pools-redesign.md | P1 | M | AJ-E3008 |
| AJ-E3013 | Desktop app sessions as full pool members through AI Juggler's connector, added with consent or guided (D-116) | E30-pools-redesign.md | P0 | L | AJ-E3006, AJ-E1902 |
| AJ-E3014 | 0.4.6's deferred pool and message findings (grid order, project-pool name, hop words, setup panel, names, delete, held messages) | E30-pools-redesign.md | P1 | M | AJ-E3013 |
| AJ-E3015 | Every CLI session a full pool member through the same connector, however it was started (0.5.10) | E30-pools-redesign.md | P0 | L | AJ-E3013 |
| AJ-E3101 | What relates to what: the map, each page's tabs, and one list for all of them | E31-everything-links.md | P0 | M | — |
| AJ-E3102 | Relations made cheap: instance and conversation indexes, and a relation-count cache | E31-everything-links.md | P0 | M | AJ-E3202 |
| AJ-E3103 | One related-items list and one row, everywhere | E31-everything-links.md | P0 | L | AJ-E3102 |
| AJ-E3104 | Every page leads to what's related: header chips and counted tabs on project, session, App, Account, pool, Mac and Tool | E31-everything-links.md | P0 | L | AJ-E3103, AJ-E3204, AJ-E3205 |
| AJ-E3105 | Every picker: suggested for where you are, then All, with search | E31-everything-links.md | P0 | M | AJ-E3102 |
| AJ-E3106 | Beside a session's conversation, what the tools' own apps show: subagents running, the sessions it started; and each tool's own marks | E31-everything-links.md | P0 | M | AJ-E3103 |
| AJ-E3201 | One word per thing: Account, App, Tool, Project, Session, on screen, in the spec and in the guide | E32-account-and-app.md | P0 | M | — |
| AJ-E3202 | Accounts and Apps stored: two additive tables, named, with plan, renewal and fee set once | E32-account-and-app.md | P0 | L | AJ-E3201 |
| AJ-E3203 | Claude app profiles found when they aren't running | E32-account-and-app.md | P1 | M | AJ-E3202 |
| AJ-E3204 | The App page | E32-account-and-app.md | P0 | L | AJ-E3202 |
| AJ-E3205 | The Account page | E32-account-and-app.md | P0 | M | AJ-E3202 |
| AJ-E3206 | Every name opens its own page | E32-account-and-app.md | P0 | M | AJ-E3204, AJ-E3205 |
| AJ-E3207 | New session: the usual choice made and said, one button, the rest a step away | E32-account-and-app.md | P0 | M | AJ-E3202 |
| AJ-E3208 | Accounts and Apps, side by side: an Apps section on the Accounts screen | E32-account-and-app.md | P0 | M | AJ-E3202, AJ-E3204 |
| AJ-E3209 | Restart a running app or profile, after a confirm | E32-account-and-app.md | P0 | S | AJ-E3208 |
| AJ-E3210 | Each App on its own sign-in's Account when a Claude app profile and its CLI share a folder (F-rc3c-3) | E32-account-and-app.md | P1 | L | AJ-E3202 |
| AJ-E3301 | The validation kit: scenario files, the reference model, the pairwise generator, timing and the walk sheet | E33-validated-by-use.md | P0 | L | — |
| AJ-E3302 | Account and App validated | E33-validated-by-use.md | P0 | M | AJ-E3301, AJ-E3207 |
| AJ-E3303 | Links validated | E33-validated-by-use.md | P0 | M | AJ-E3301, AJ-E3105 |
| AJ-E3304 | Pools validated: the exhaustive tables, the pairs, and P1–P11 by hand | E33-validated-by-use.md | P0 | L | AJ-E3301, AJ-E3009 |
| AJ-E3305 | Every 0.4 screen scored against the 14 principles | E33-validated-by-use.md | P1 | M | AJ-E3301 |
| AJ-E3306 | The release candidate walked whole: every scenario again, a day in the life, the load | E33-validated-by-use.md | P0 | L | AJ-E3302, AJ-E3303, AJ-E3304, AJ-E3305 |
| AJ-E3307 | Persona-based validation: personas walk their day from first run, scored as users feel it | E33-validated-by-use.md | P0 | L | AJ-E3301 |
| AJ-E3308 | Releases that don't stall | E33-validated-by-use.md | P1 | M | — |
| AJ-E3401 | The typed conversation: images, links, diffs, output, plans, thinking, tokens, subagents | E34-reply-and-read.md | P0 | L | — |
| AJ-E3402 | Find in a conversation | E34-reply-and-read.md | P0 | M | AJ-E3401 |
| AJ-E3403 | One composer for the sessions AI Juggler can answer | E34-reply-and-read.md | P0 | M | AJ-E3401 |
| AJ-E3404 | Where the input would be: how this session can be answered | E34-reply-and-read.md | P0 | S | AJ-E3403 |
| AJ-E3405 | Quick reply from Needs you and a notification | E34-reply-and-read.md | P0 | S | AJ-E3403, AJ-E3404 |
| AJ-E3501 | The Floor window: crates, a native surface, input and the draw-on-change loop | E35-the-floor.md | P0 | L | — |
| AJ-E3502 | Memory settled: the drawables held while animating | E35-the-floor.md | P0 | S | AJ-E3501 |
| AJ-E3503 | The office model: cells, order, sizes, floors and saved choices | E35-the-floor.md | P0 | L | — |
| AJ-E3504 | Style families as tool data, and each area's kit | E35-the-floor.md | P0 | M | AJ-E3503 |
| AJ-E3505 | The feed: one snapshot from the backend, for the Floor and its list | E35-the-floor.md | P0 | L | AJ-E3503 |
| AJ-E3506 | Models, textures and the scene | E35-the-floor.md | P0 | L | AJ-E3503, AJ-E3504 |
| AJ-E3507 | The renderer: the pixel look, picking and the orbit camera | E35-the-floor.md | P0 | L | AJ-E3501, AJ-E3506 |
| AJ-E3508 | The floor logo: the tool's mark and the Account's initials | E35-the-floor.md | P0 | M | AJ-E3505, AJ-E3507 |
| AJ-E3509 | Signals from real data: every row of the table | E35-the-floor.md | P0 | L | AJ-E3505, AJ-E3507 |
| AJ-E3510 | Doors and play: hover, clicks, keys and the fun touches | E35-the-floor.md | P0 | M | AJ-E3509 |
| AJ-E3511 | Settings › The Floor, and Re-create | E35-the-floor.md | P0 | S | AJ-E3503 |
| AJ-E3512 | The Floor list in the main window: the same facts, accessible | E35-the-floor.md | P0 | M | AJ-E3505, AJ-E3510, AJ-E3511 |
| AJ-E3513 | The Floor's gates: a gallery of golden frames, budgets and the other systems | E35-the-floor.md | P0 | M | AJ-E3502, AJ-E3508, AJ-E3509, AJ-E3510, AJ-E3512 |
| AJ-E3514 | Walked by hand: persona walks on the release build | E35-the-floor.md | P0 | S | AJ-E3513 |
| AJ-E3515 | Labels by zoom: flags that stay readable, attention first | E35-the-floor.md | P0 | M | — |
| AJ-E3516 | One floor at a time: lift buttons, tab counts and the tower | E35-the-floor.md | P0 | M | — |
| AJ-E3517 | Hover cards: what they ask or do, and where to answer | E35-the-floor.md | P0 | M | AJ-E3505 |
| AJ-E3518 | Inactive Apps: lights off, dust and dust sheets | E35-the-floor.md | P1 | S | AJ-E3521 |
| AJ-E3519 | The View menu, top right | E35-the-floor.md | P1 | S | AJ-E3515 |
| AJ-E3520 | Day and night from the Mac's clock | E35-the-floor.md | P1 | S | AJ-E3521 |
| AJ-E3521 | The reworked look: light, shadow, occlusion and grade | E35-the-floor.md | P0 | M | — |
| AJ-E3601 | The calm foundation: tokens, attentionLevel(), the OS settings, the beta-only classic flag and the validation kit | E36-calm-attention.md | P0 | L | — |
| AJ-E3602 | One count of what needs you: L2 and L3, in the rail, the bell, the title and the tray | E36-calm-attention.md | P0 | S | AJ-E3601 |
| AJ-E3603 | The rail and the header, calm | E36-calm-attention.md | P0 | M | AJ-E3601, AJ-E3602 |
| AJ-E3604 | Projects, calm: the Projects screen and the project page | E36-calm-attention.md | P0 | M | AJ-E3601, AJ-E3603 |
| AJ-E3605 | Pools, calm, on 0.4.6's calm pool redesign | E36-calm-attention.md | P0 | M | AJ-E3601, AJ-E3603, 0.4.6's calm pool redesign merged into release/0.5 |
| AJ-E3606 | Tasks, calm | E36-calm-attention.md | P0 | S | AJ-E3601, AJ-E3603 |
| AJ-E3607 | Accounts and Apps, calm: the Accounts screen, the Account page and the App page | E36-calm-attention.md | P0 | M | AJ-E3601, AJ-E3603 |
| AJ-E3608 | Usage, calm | E36-calm-attention.md | P0 | S | AJ-E3601, AJ-E3603 |
| AJ-E3609 | History, calm | E36-calm-attention.md | P1 | S | AJ-E3601, AJ-E3603 |
| AJ-E3610 | This Mac, calm: This Mac, Processes and your Macs | E36-calm-attention.md | P1 | S | AJ-E3601, AJ-E3603 |
| AJ-E3611 | The session pages, calm | E36-calm-attention.md | P0 | M | AJ-E3601, AJ-E3603 |
| AJ-E3612 | Settings, calm | E36-calm-attention.md | P1 | S | AJ-E3601, AJ-E3603 |
| AJ-E3613 | First run, calm | E36-calm-attention.md | P1 | S | AJ-E3601, AJ-E3603 |
| AJ-E3614 | Sheets, dialogs and toasts, calm | E36-calm-attention.md | P1 | M | AJ-E3601, AJ-E3603 |
| AJ-E3615 | The menu-bar menu and notifications, calm | E36-calm-attention.md | P1 | S | AJ-E3601, AJ-E3602 |
| AJ-E3616 | The Floor's HUD and list, calm where it applies | E36-calm-attention.md | P1 | S | AJ-E3601, AJ-E3603 |
| AJ-E3617 | The calm app closed: the classic flag removed, the principles and the guide written, the whole app walked | E36-calm-attention.md | P0 | S | AJ-E3602…AJ-E3616, AJ-E3701 |
| AJ-E3618 | Making and editing screens, rich: the audit's worst list and the shared kit | E36-calm-attention.md | P0 | M | AJ-E3601 |
| AJ-E3619 | Making and editing screens, rich: the worst 25 rebuilt, starting with Notifications, Add app and Add account | E36-calm-attention.md | P0 | XL | AJ-E3618 |
| AJ-E3701 | Home in two columns: the layout, Your apps and Runway by account (Home's calm pass) | E37-home-activity-feed.md | P0 | M | AJ-E3601, AJ-E3602 |
| AJ-E3702 | The feed: pinned needs, the stream, rollups, the away digest, the new-updates pill, filters, paging and the voice (F1) | E37-home-activity-feed.md | P0 | XL | AJ-E3701 |
| AJ-E3703 | The agent's own last reply, quoted behind "show last messages" (a+) | E37-home-activity-feed.md | P1 | S | AJ-E3702 |
| AJ-E3704 | The journal gaps the feed needs: a switch's completion time, runway crossings, a daily usage digest, and the files a session left (F2: G2, G3, G6, G7) | E37-home-activity-feed.md | P1 | M | AJ-E3702 |
| AJ-E3705 | Other apps' conversation state changes and a turn's end, persisted (F2: G4) | E37-home-activity-feed.md | P1 | M | AJ-E3702 |
| AJ-E3706 | Git commits, pull requests and the task-close note in the feed, through the adapters (F3: G1, G5) | E37-home-activity-feed.md | P1 | M | AJ-E3702 |
| AJ-E3707 | The feed's accessibility: the feed pattern, keys and one batched announcement | E37-home-activity-feed.md | P0 | S | AJ-E3702 |
| AJ-E3708 | Per-agent excerpts from what agents already write, through the adapters (A) | E37-home-activity-feed.md | P0 | L | AJ-E3702 |
| AJ-E3709 | On-device summary lines: the multi-angle research pass (B research) | E37-home-activity-feed.md | P0 | M | AJ-E3702 |
| AJ-E3710 | On-device summary lines: the design, an ADR for a pluggable SummaryEngine (B design) | E37-home-activity-feed.md | P0 | M | AJ-E3709 |
| AJ-E3711 | On-device summary lines: detection, the three tiers, the automatic fetch, the notice and the Settings switch (B build) | E37-home-activity-feed.md | P0 | XL | AJ-E3710 |
| AJ-E3712 | The digest: a cross-agent scheduler, the feed's digest item, consolidated notifications and the non-AI rollup | E37-home-activity-feed.md | P0 | XL | AJ-E3702, AJ-E3708, AJ-E3802, AJ-E3819 |
| AJ-E3713 | Home's feed tells the story: posts with a gesture bar, threads instead of rows, a feed that learns from more and less | E37-home-activity-feed.md | P0 | L | AJ-E3701, AJ-E3831, ADR-0037 |
| AJ-E3715 | A day of notices never pushes the overnight reports off Home's first page: folds on the server, across the paging cursor | E37-home-activity-feed.md | P1 | M | AJ-E3712, AJ-E3870 |
| AJ-E3716 | The Needs you lens never says "nothing" under needs Home already shows | E37-home-activity-feed.md | P2 | S | AJ-E3713 |
| AJ-E3801 | The AI-jobs router: the ADR (jobs, engines, capabilities) | E38-chat.md | P0 | M | AJ-E3710 |
| AJ-E3802 | The router and the seam: jobs, engines, capabilities, hidden when no engine | E38-chat.md | P0 | L | AJ-E3801, AJ-E3708 |
| AJ-E3803 | Disk rules: one downloaded model, approval for more, Settings total and Remove, free-disk margin | E38-chat.md | P0 | M | AJ-E3802 |
| AJ-E3804 | Chat v1: the top-right icon, the side panel, calm design and accessibility | E38-chat.md | P0 | L | AJ-E3802, AJ-E3708 |
| AJ-E3805 | Chat v1's look-up tools over AI Juggler's data, with sources and "I don't know" | E38-chat.md | P0 | XL | AJ-E3802, AJ-E3708 |
| AJ-E3806 | The guard for Chat: tool results as quoted data, injection removed, answers checked against the facts | E38-chat.md | P0 | M | AJ-E3805 |
| AJ-E3807 | The no-model panel: look-ups that need no AI, and the approved download offer | E38-chat.md | P1 | M | AJ-E3804, AJ-E3803 |
| AJ-E3808 | Chat history: local, clearable, never off the Mac | E38-chat.md | P1 | S | AJ-E3804 |
| AJ-E3809 | The newcomer walk: Chat v1 on a real Mac, by hand | E38-chat.md | P0 | M | AJ-E3804…AJ-E3808 |
| AJ-E3810 | The `models` section of the remote config: an ADR amendment first | E38-chat.md | P0 | M | AJ-E3802 |
| AJ-E3811 | The recommendation: the best model for this Mac, Apple's first when it passes | E38-chat.md | P0 | M | AJ-E3810, AJ-E3802 |
| AJ-E3812 | Settings > AI > Models: Recommended, Other tested models, Installed | E38-chat.md | P0 | XL | AJ-E3810, AJ-E3811, AJ-E3803, AJ-E3618 |
| AJ-E3813 | Downloads: one click, the size shown, a free-disk check, a verified hash, approval for each extra model | E38-chat.md | P0 | L | AJ-E3810, AJ-E3803 |
| AJ-E3814 | The watch model: a typed rule over the event stream, evaluated deterministically | E38-chat.md | P0 | XL | AJ-E3802, AJ-E3702, AJ-E3819 |
| AJ-E3815 | Chat creates, changes and removes watches, after the user confirms | E38-chat.md | P0 | L | AJ-E3814, AJ-E3804, AJ-E3806 |
| AJ-E3816 | The Watches view: list, edit and expire watches in rich mode | E38-chat.md | P0 | L | AJ-E3814, AJ-E3618 |
| AJ-E3817 | Watch alerts through the existing notification path: quiet hours, consolidation, dismissal | E38-chat.md | P0 | M | AJ-E3814, AJ-E3712, AJ-E3819 |
| AJ-E3818 | The harness for the digest (job e) and watch parsing (job f), on D-130's criteria | E38-chat.md | P0 | L | AJ-E3709, AJ-E3712, AJ-E3815 |
| AJ-E3819 | Chat memory, short and long term, with context budgets (ADR-0037) | E38-chat.md | P0 | XL | AJ-E3804, AJ-E3805, AJ-E3808, AJ-E3815 |
| AJ-E3820 | The turn review: the code-only review, the model's Beta lines on it, and where it shows | E38-chat.md | P0 | L | AJ-E3802, AJ-E3705, AJ-E3806 |
| AJ-E3821 | Remove frees a model's disk at once: the local helper lets go of the file before it is deleted | E38-chat.md | P1 | S | AJ-E3803 |
| AJ-E3822 | Helpers never share an identifier across identities, and every one names itself: no "(null) differs from previously opened versions" prompt | E38-chat.md | P1 | S | AJ-E3802 |
| AJ-E3823 | One engine-setup guide for Bot: what this Mac can do, Apple's AI first, Qwen named and explained, never a bare "Download · 1.8 GB" | E38-chat.md | P0 | M | AJ-E3822, AJ-E1545, AJ-E1547 |
| AJ-E3824 | Search (⌘K) takes over everything the no-AI Bot did: record look-ups, the "go straight to" shortcuts, and Watch a session | E38-chat.md | P0 | M | AJ-E3823 |
| AJ-E3825 | Bot is a conversation through the real model: every question reaches it, the engine is started and checked, its name is shown, a failure is said with its fix | E38-chat.md | P0 | L | AJ-E3806, AJ-E3823 |
| AJ-E3826 | Settings › AI › Models says what Bot uses and whether it runs, in plain words | E38-chat.md | P1 | M | AJ-E3825 |
| AJ-E3827 | Research note: getting turn reviews, feed lines, the digest and watches to pass on Apple's model | E38-chat.md | P1 | M | AJ-E3826 |
| AJ-E3829 | Bot's real-model check on the reference Mac, in the release gate for any AI change | E38-chat.md | P0 | M | AJ-E3825 |
| AJ-E3830 | Bot fills the Watches form: a one-target draft with an enum for what can't be watched, two small calls, sampled retries | E38-chat.md | P1 | M | AJ-E3709, AJ-E3825 |
| AJ-E3831 | Feed line ("pick, don't write") and digest (map and reduce): one harness round each, on only if preferred | E38-chat.md | P1 | M | AJ-E3709 |
| AJ-E3832 | Bot's world model: the `gyrus` crate, a typed graph in memory over SQLite (ADR-0038, D-150) | E38-chat.md | P0 | XL | ADR-0037, ADR-0038 |
| AJ-E3833 | 0.5.2's walk polish carried to 0.5.3: Bot's found rows, the form's reply, a small untitled window, the edits turn's review lines | E38-chat.md | P2 | S | AJ-E3820, AJ-E3830 |
| AJ-E3834 | Bot's panel has two modes, docked and overlay, with a pin to switch; the default follows the room left | E38-chat.md | P1 | M | AJ-E3804, AJ-E2114 |
| AJ-E3835 | One AI broker: every model call through one queue with priority lanes, one warm instance per model (ADR-0041, D-163) | E38-chat.md | P0 | L | AJ-E3829, AJ-E3802 |
| AJ-E3836 | Bot as an agent harness: a tool loop over typed read-only tools, references, sub-agents and background jobs (ADR-0040, D-162) | E38-chat.md | P0 | XL | AJ-E3835, AJ-E3829, AJ-E3832, AJ-E3819 |
| AJ-E3837 | Bot's 0.6 design ruling: stages, approvals, engines, and the three modes on them (0.6, D-123) | E38-chat.md | P0 | M | AJ-E3835, AJ-E3836, D-164 |
| AJ-E3838 | The threat-model ADR for Bot's write tools (0.6, D-164) | E38-chat.md | P0 | M | AJ-E3837 |
| AJ-E3839 | The act seam: one registry in the harness, acts by target id, through the broker, rate-limited (0.6, D-164) | E38-chat.md | P0 | L | AJ-E3837, AJ-E3838, AJ-E3835, AJ-E3836 |
| AJ-E3840 | The hard floor: what no mode lifts (0.6, D-164) | E38-chat.md | P0 | M | AJ-E3839 |
| AJ-E3841 | Every mode's safety: the audit log Bot can't switch off, undo, the kill switch, expiring grants, cost caps shown (0.6, D-123, D-164) | E38-chat.md | P0 | L | AJ-E3839, AJ-E3840 |
| AJ-E3842 | The three modes: Manual, Auto and YOLO per tool, plugin or server, with a global default (0.6, D-164) | E38-chat.md | P0 | M | AJ-E3839, AJ-E3841 |
| AJ-E3843 | Manual: the confirm card names the act and its target by id; the first acts are start, stop and hand over (0.6, D-123, D-136) | E38-chat.md | P0 | L | AJ-E3842, AJ-E3804, AJ-E3830, AJ-E3859 |
| AJ-E3844 | Acting on CLIs and SDK-embedded tools through our own runtime (0.6, D-164, D-66) | E38-chat.md | P0 | L | AJ-E3843, AJ-E3838 |
| AJ-E3845 | Auto: an AI judge on the world model, in the broker's lane 2, with a never-auto list and its accuracy measured (0.6, D-123 stage 3, D-164, D-157) | E38-chat.md | P1 | XL | AJ-E3843, AJ-E3841, AJ-E3832, AJ-E3838 |
| AJ-E3846 | YOLO: everything above the hard floor, the user's explicit choice per tool, plugin or server (0.6, D-164) | E38-chat.md | P2 | S | AJ-E3845, AJ-E3840, AJ-E3841, the maintainer's decision on YOLO on shared or work machines (D-164) |
| AJ-E3847 | The plugin format: a signed manifest, run out of process in a sandbox, tools into the harness's registry (0.6, D-164) | E38-chat.md | P0 | XL | AJ-E3838, AJ-E3839 |
| AJ-E3848 | Plugins: install, update and a catalog (0.6, D-164) | E38-chat.md | P0 | L | AJ-E3847, the maintainer's decision on the catalog's hosting (catalog only, D-164) |
| AJ-E3849 | The MCP client: the user's servers (stdio, HTTP) as Bot's tools, added in AI Juggler, credentials in the Keychain (0.6, D-164) | E38-chat.md | P0 | L | AJ-E3838, AJ-E3839 |
| AJ-E3850 | MCP import from Claude Code and Codex configs: read-only, a yes per server (0.6, D-164) | E38-chat.md | P1 | M | AJ-E3849, AJ-E1507 |
| AJ-E3851 | The GitHub plugin: issues, pull requests and CI (0.6, D-164) | E38-chat.md | P0 | L | AJ-E3847, AJ-E3848, AJ-E3843 |
| AJ-E3852 | The Gmail plugin: read and draft; sending always asks (0.6, D-164) | E38-chat.md | P1 | L | AJ-E3847, AJ-E3848, AJ-E3843 |
| AJ-E3853 | The Datadog plugin: monitors and logs (0.6, D-164) | E38-chat.md | P1 | M | AJ-E3847, AJ-E3848, AJ-E3843 |
| AJ-E3854 | The Sentry plugin: issues and events (0.6, D-164) | E38-chat.md | P1 | M | AJ-E3847, AJ-E3848, AJ-E3843 |
| AJ-E3855 | The Terminal plugin: commands in a chosen folder, through the permission system (0.6, D-164) | E38-chat.md | P0 | L | AJ-E3847, AJ-E3848, AJ-E3843, AJ-E3840 |
| AJ-E3856 | Computer Control on macOS: Accessibility first, screenshots with an action model only where it can't reach, prompts primed, keystrokes guarded (0.6, D-164) | E38-chat.md | P0 | XL | AJ-E3843, AJ-E3838, AJ-E3840, AJ-E3841, AJ-E1547 |
| AJ-E3857 | Computer Control on Windows: UI Automation first, screenshots as the fallback, the same guard (0.6, D-164, D-52) | E38-chat.md | P1 | XL | AJ-E3856, AJ-E2601, AJ-E2615 |
| AJ-E3858 | 0.6 Bot acts, proven: real-model and lab walks for every acting part (0.6, D-164, D-137) | E38-chat.md | P0 | L | AJ-E3840…AJ-E3857, AJ-E3859…AJ-E3865 |
| AJ-E3859 | The one action registry, shared by the UI and Bot, and its parity lint (0.6, D-165) | E38-chat.md | P0 | XL | AJ-E3837, AJ-E3838, AJ-E3839, AJ-E1537, AJ-E2106 |
| AJ-E3860 | The guided switch: "Switch this session to Personal", through the same preflight, in the conversation or the switch screen pre-filled (0.6, D-165) | E38-chat.md | P0 | L | AJ-E3859, AJ-E3843, AJ-E1542, AJ-E1543, AJ-E213 |
| AJ-E3861 | Navigation and the first acts: open or Go to an App, profile or session, show me, a new session, start or stop an App (0.6, D-165, D-136) | E38-chat.md | P0 | L | AJ-E3859, AJ-E3843, AJ-E2102, AJ-E2112, AJ-E3207 |
| AJ-E3862 | The rest of the app's actions, batch 1: sessions and projects (rename, pin, archive, snooze and mute, mark, replay, move to another Mac, tidy up, remove and delete) (0.6, D-165) | E38-chat.md | P1 | L | AJ-E3859, AJ-E3861 |
| AJ-E3863 | The rest of the app's actions, batch 2: pools, watches, tasks, Accounts' and Apps' actions, and settings changes (0.6, D-165) | E38-chat.md | P1 | L | AJ-E3859, AJ-E3861, AJ-E3830 |
| AJ-E3864 | The rest of the app's actions, batch 3: adding an Account or App and setting up a pool, as guided processes (0.6, D-165) | E38-chat.md | P1 | L | AJ-E3860, AJ-E3863, AJ-E3619 |
| AJ-E3865 | The parity checklist: every UI action and its registry status, generated and kept current; 0.6 ships with no missing row (0.6, D-165) | E38-chat.md | P0 | M | AJ-E3859, AJ-E3860…AJ-E3864 |
| AJ-E3866 | A quoted name takes its cited row's own spelling (0.5.9, the 0.5.8 gate) | E38-chat.md | P1 | S | AJ-E3829 |
| AJ-E3867 | No bare "(." after a cut label (0.5.9, the 0.5.8 gate) | E38-chat.md | P1 | S | AJ-E3829 |
| AJ-E3868 | The cite check reads a name with punctuation inside its quotes (0.5.9, the 0.5.8 gate) | E38-chat.md | P1 | S | AJ-E3829 |
| AJ-E3869 | Context lines never echoed into a reply (0.5.9, the 0.5.8 gate) | E38-chat.md | P2 | S | AJ-E3829 |
| AJ-E3870 | Bot's reports are never rolled into the away digest; no feed row reads "Something changed." (0.5.9, found on 0.5.8) | E38-chat.md | P1 | S | AJ-E3712 |
| AJ-E3871 | Bot onboarding: set up by talking to Bot, skippable and resumable (0.5.10, design first) | E38-chat.md | P1 | L | AJ-E3872 |
| AJ-E3872 | Bot's knowledge base: the guide and its own features as world-model nodes in every call's context (0.5.9) | E38-chat.md | P0 | M | AJ-E3836 |
| AJ-E3873 | Bot remembers who it talks to: remember for what the user says of themselves, the user's card in every call (0.5.9) | E38-chat.md | P0 | M | AJ-E3836 |
| AJ-E3874 | Every Bot record opens on its own page; the room claim says how old its reading is (0.5.9, found on 0.5.8) | E38-chat.md | P0 | S | AJ-E3829 |
| AJ-E3875 | Bot's Accounts are the Accounts screen's: counted, listed and ranked by Account, folders under it (0.5.9, found on 0.5.8) | E38-chat.md | P0 | M | AJ-E3874 |
| AJ-E3876 | Usage readings kept fresh: every Account under 15 minutes by each tool's own route; ages everywhere; Bot refreshes first (0.5.9, D-197) | E38-chat.md | P0 | L | AJ-E3875 |
| AJ-E3877 | The Codex app's agents give their progress note: Route K's identity probe, then a pull `progress_note` (after the probe; D-196) | E38-chat.md | P2 | M | AJ-E3876 |
| AJ-E3878 | Bot's reports are reasoned per-project briefings: groups with links, measured progress only, the agents' own progress notes (0.5.9 headline, D-196) | E38-chat.md | P0 | XL | AJ-E3872, AJ-E3836 |
| AJ-E3879 | Bot states its own acts: the answer tool's structured `did` list, checked against the tool log in every language; retire `claimed_act`'s word lists | E38-chat.md | P1 | M | AJ-E3878 |
| AJ-E3880 | Persona must-pass rows Apple's on-device model still misses after 0.5.9's pipeline audit: 42, 63, 64, and 65's stray sentence | E38-chat.md | P1 | M | AJ-E3879 |
| AJ-E3881 | A report-schedule wish said in chat is offered as the report-settings card, not kept only as a note (Bot 0.6) | E38-chat.md | P2 | S | AJ-E3880 |
| AJ-E3882 | Bot memory v2 (1): the registry: every kind is a pack row | E38-chat.md | P0 | M | AJ-E3875 |
| AJ-E3883 | Bot memory v2 (2): one key per thing: Accounts re-keyed, names kept, old nodes migrated | E38-chat.md | P0 | L | AJ-E3882 |
| AJ-E3884 | Bot memory v2 (3): what happened is an Event; repeats become one Pattern with counts and dates | E38-chat.md | P0 | L | AJ-E3883 |
| AJ-E3886 | Bot memory v2 (5): the world model's smart context fully on: questions on every engine, declared links written, the phrase index filled | E38-chat.md | P0 | M | AJ-E3883 |
| AJ-E3885 | Bot memory v2 (4): the consumers read the new memory: smart context, Bot's tools, briefings, learning, watches and settings, forget | E38-chat.md | P0 | L | AJ-E3884 |
| AJ-E3887 | Bot memory v2 (6): the memory screen and map: named memories with counts, dates and the events they rest on | E38-chat.md | P0 | L | AJ-E3884 |
| AJ-E3888 | Bot memory v2 (7): the gates: memory rows in the persona bank, the cost and ablation gates, and the real-model run | E38-chat.md | P0 | M | AJ-E3887 |
Total: 607 tasks. Regenerate/verify: `grep -h '^### AJ-' docs/tasks/E*.md | wc -l` must equal this count.
Status of every task at generation: TODO. The epic files are canonical; this catalog is an index, never edited to claim progress.
