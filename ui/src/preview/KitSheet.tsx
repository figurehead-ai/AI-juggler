/**
 * AJ-E3618 (D-126): the making and editing kit on one page, drawn by the
 * real components, so a reviewer can hold it beside the d126 kit mock and
 * a builder can see every piece in both themes. It opens only in the
 * design preview (a plain browser, no live backend) at `?kit`; the app
 * never shows it. Fixture words only (work, side projects).
 *
 * Each card is one piece, as the mock lays them out: type and Section;
 * buttons, segmented and tags; ToolLogo; CheckRow and ToggleRow;
 * RadioCard; the fields; Alert; step marks and FlowHead; the "What
 * happens" panel with CarryList; and the live preview and its strip.
 */
import { useState, type JSX, type ReactNode } from "react";
import { Alert } from "../components/Alert";
import { CarryList, Fact, FactPanel } from "../components/FactPanel";
import { FlowHead } from "../components/FlowLayout";
import { FlowPreview, FlowPreviewStrip, PreviewLine } from "../components/FlowPreview";
import { Pill, RecommendedTag, StatePill } from "../components/Pill";
import { Section } from "../components/Section";
import { StepMarks } from "../components/StepMarks";
import { ToolLogo } from "../components/ToolLogo";
import { CheckRow, DateField, RadioCard, RadioCards, RowList, Segmented, TimeField, ToggleRow } from "../components/controls";
import { IconBell, IconCopy, IconFolderOpen, IconKey } from "../components/icons-actions";
import { IconMessage } from "../components/icons-canvas";
import { Button } from "../components/primitives";
import { IconProfiles } from "../components/icons";

const COPIED = { label: "Copied", items: ["MCP servers", "Permissions", "Status line"] };
const NEVER = { label: "Never copied", items: ["Sign-in", "History", "Caches"] };

function Piece({ title, children, wide = false }: { title: string; children: ReactNode; wide?: boolean }): JSX.Element {
  return (
    <section aria-label={title} className={"flex min-w-0 flex-col gap-4 rounded-card bg-surface p-5 " + (wide ? "min-[1200px]:col-span-2" : "")} data-testid="kit-piece">
      <h2 className="section-label">{title}</h2>
      {children}
    </section>
  );
}

export function KitSheet(): JSX.Element {
  const [lead, setLead] = useState("claude-code");
  const [view, setView] = useState<"diagram" | "list">("diagram");
  const [night, setNight] = useState(true);
  const [waits, setWaits] = useState(true);
  const [almost, setAlmost] = useState(false);
  const [copy, setCopy] = useState(true);
  const [renews, setRenews] = useState<string | null>("2026-12-12");
  const [from, setFrom] = useState<string | null>("22:00");
  const [to, setTo] = useState<string | null>("07:00");
  return (
    <main className="min-h-dvh bg-canvas px-4 py-8 text-ink min-[700px]:px-8" data-testid="kit-sheet">
      <div className="mx-auto flex max-w-[1400px] flex-col gap-6">
        <header className="flex flex-wrap items-baseline gap-x-3 gap-y-1">
          <h1 className="type-title">Making and editing kit</h1>
          <p className="type-help">The same tokens, type and icons as the calm screens; the accent for choice, progress and previews.</p>
        </header>
        <div className="grid grid-cols-1 gap-5 min-[1200px]:grid-cols-3">
          <Piece title="Type and Section">
            <FlowHead eyebrow="Step 1 of 2" title="A fresh Claude Code app" testId="kit-head">
              Its own folder, apart from what you use now.
            </FlowHead>
            <Section title="Quiet hours" help="Notifications wait till they end">
              <RowList>
                <ToggleRow icon={IconBell} title="Hold notifications at night" help="22:00 to 07:00 · nothing is dropped" checked={night} onChange={setNight} />
              </RowList>
            </Section>
          </Piece>

          <Piece title="Buttons, segmented and tags">
            <div className="flex flex-wrap items-center gap-2">
              <Button variant="primary">Create and sign in</Button>
              <Button variant="secondary">Add, sign in later</Button>
              <Button variant="ghost">Cancel</Button>
            </div>
            <div className="flex">
              <Segmented
                label="View"
                value={view}
                onChange={setView}
                segments={[
                  { value: "diagram", label: "Diagram" },
                  { value: "list", label: "List" },
                ]}
              />
            </div>
            <div className="flex flex-wrap items-center gap-2">
              <Pill tone="neutral">web</Pill>
              <StatePill variant="progress">Setting up · 5 of 6</StatePill>
              <RecommendedTag />
              <StatePill variant="done">Done</StatePill>
              <StatePill variant="asks">Asks you</StatePill>
              <StatePill variant="error">Stopped with an error</StatePill>
            </div>
          </Piece>

          <Piece title="ToolLogo">
            <div className="flex flex-wrap items-end gap-6">
              {(
                [
                  ["claude-code", "desktop", "Desktop app"],
                  ["codex", "desktop", "Desktop app"],
                  ["claude-code", "cli", "CLI"],
                  ["opencode", "cli", "No icon here"],
                ] as const
              ).map(([tool, kind, words]) => (
                <span key={`${tool}-${kind}`} className="flex flex-col items-center gap-2 text-meta text-ink-2">
                  <ToolLogo tool={tool} kind={kind} size={40} />
                  {words}
                </span>
              ))}
            </div>
            <p className="text-meta text-ink-2">24 in rows · 32 in cards and choice rows · 40 on choices. Read at run time from the app on this computer, never bundled.</p>
          </Piece>

          <Piece title="CheckRow and ToggleRow">
            <RowList>
              <ToggleRow icon={IconMessage} title="A session waits for you" help="It asked a question or wants your OK" checked={waits} onChange={setWaits} />
              <ToggleRow icon={IconBell} title="An account is almost out" help="Once until it resets" checked={almost} onChange={setAlmost} />
              <CheckRow icon={IconCopy} title="Copy settings from work" help="MCP servers, permissions, status line" checked={copy} onChange={setCopy} />
            </RowList>
          </Piece>

          <Piece title="RadioCard">
            <RadioCards label="Who leads" value={lead} onChange={setLead}>
              <RadioCard value="claude-code" logo={<ToolLogo tool="claude-code" kind="cli" size={40} />} title="Claude Code" sub="Installed · CLI">
                <span className="mt-1 flex">
                  <RecommendedTag />
                </span>
              </RadioCard>
              <RadioCard value="codex" logo={<ToolLogo tool="codex" size={40} />} title="Codex" sub="Installed · desktop app and CLI" />
              <RadioCard value="kimi-code" logo={<ToolLogo tool="kimi-code" kind="cli" size={40} />} title="Kimi Code" sub="Not signed in yet" disabled reason="Sign in to Kimi Code first; it can lead then." />
            </RadioCards>
          </Piece>

          <Piece title="Fields">
            <div className="flex flex-col gap-1.5">
              <span className="text-body font-medium text-ink" id="kit-renews">
                Renews on
              </span>
              <DateField value={renews} onCommit={setRenews} labelledBy="kit-renews" className="max-w-[280px]" />
            </div>
            <div className="flex flex-col gap-1.5">
              <span className="text-body font-medium text-ink" id="kit-quiet">
                Quiet from
              </span>
              <div className="flex items-center gap-2 text-meta text-ink-2">
                <TimeField value={from} onCommit={setFrom} labelledBy="kit-quiet" className="w-24" />
                to
                <TimeField value={to} onCommit={setTo} ariaLabel="Quiet until" className="w-24" />
              </div>
            </div>
          </Piece>

          <Piece title="Alert: three levels">
            <Alert level="info" title="Info.">
              A fact, never amber: each app has its own folder.
            </Alert>
            <Alert level="needs-you" title="Needs you." actions={<Button variant="secondary">Sign in</Button>}>
              Only when you must act: work needs its sign-in.
            </Alert>
            <Alert level="broken" title="Broken." actions={<Button variant="secondary">Restart it</Button>}>
              Something failed: the pool's bridge stopped.
            </Alert>
          </Piece>

          <Piece title="Step marks, What happens and CarryList" wide>
            <StepMarks steps={["Name it", "Sign in"]} step={0} testId="kit-step-marks" />
            <Section title="What happens">
              <FactPanel label="What happens">
                <Fact icon={IconFolderOpen} label="Makes">
                  Its own folder, apart from work
                </Fact>
                <Fact icon={IconKey} label="Signs in">
                  With Claude Code's own page; AI Juggler never sees your password
                </Fact>
                <Fact icon={IconProfiles} label="After">
                  Shows in the rail and Accounts once made
                </Fact>
              </FactPanel>
            </Section>
            <CarryList label="What it copies from work" yes={COPIED} no={NEVER} />
          </Piece>

          <Piece title="Live preview">
            <FlowPreview hero={{ logo: <ToolLogo tool="claude-code" kind="cli" size={40} />, title: "Side projects", sub: "Claude Code · not signed in yet" }} next="Next: sign in now, or later from Accounts">
              <PreviewLine icon={IconFolderOpen}>Its own folder, apart from work</PreviewLine>
              <PreviewLine icon={IconCopy} on>
                Settings from work: 3 kinds
              </PreviewLine>
              <PreviewLine icon={IconKey}>Signs in with Claude Code's own page</PreviewLine>
              <PreviewLine icon={IconProfiles} pending>
                Shows in the rail and Accounts once made
              </PreviewLine>
            </FlowPreview>
            <FlowPreviewStrip hero={{ logo: <ToolLogo tool="claude-code" size={24} />, title: "Side projects" }} summary="its own folder · settings from work" />
            <p className="text-meta text-ink-2">The preview folds to this strip under 960 px, or under 1180 px in a flow with its steps column beside it.</p>
          </Piece>
        </div>
      </div>
    </main>
  );
}
