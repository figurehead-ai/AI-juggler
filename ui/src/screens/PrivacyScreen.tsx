/**
 * AJ-E1518 — the Privacy page: what AI Juggler reads, changes and sends,
 * and what it never does. Every line comes from `lib/trust-claims.json`,
 * the same list `docs/guide/trust.md` carries, and names the tests that
 * prove it (`crates/juggler-app/tests/trust.rs` checks each one exists).
 * The tests stay behind each line's disclosure (D-25). Below, what each
 * tool's own terms say about several accounts, from its adapter.
 */
import type { JSX, ReactNode } from "react";
import { ToolMark } from "../components/ToolMark";
import { Disclosure } from "../components/controls";
import { PROVIDERS_TERMS } from "./FirstRunSteps";
import { useTools } from "../lib/tools";
import claims from "../lib/trust-claims.json";
import { trustOpen, type TrustLink } from "../lib/ipc/trust";

/** The day, in the user's own words ("Oct 23, 2026"), for the `YYYY-MM-DD` a terms line was checked on. */
function checkedWords(day: string): string {
  const date = new Date(`${day}T12:00:00`);
  return Number.isNaN(date.getTime()) ? day : date.toLocaleDateString([], { day: "numeric", month: "short", year: "numeric" });
}

/** A link out of the app: the app picks the address (`trust_open`). */
function OutLink({ to, children, className = "" }: { to: TrustLink; children: ReactNode; className?: string }): JSX.Element {
  return (
    <button type="button" onClick={() => void trustOpen(to)} className={`text-accent underline underline-offset-2 ${className}`}>
      {children}
    </button>
  );
}

function Section({ id, title, children }: { id: string; title: string; children: ReactNode }): JSX.Element {
  return (
    <section aria-labelledby={`${id}-title`} className="flex flex-col gap-2" data-testid={`privacy-${id}`}>
      <h3 id={`${id}-title`} className="px-1 text-section font-semibold text-ink">
        {title}
      </h3>
      {/* AJ-E3612 (PAT-SURF-1/2, CRD-3): a Settings section's card, its
          tone only (the frame shows under Increase Contrast), claims
          apart by space, no rules, no shadow. */}
      <ul className="flex flex-col gap-0.5 rounded-card bg-surface px-4 py-2 inset-ring-1 inset-ring-frame">{children}</ul>
    </section>
  );
}

function ClaimRow({ text, tests }: { text: string; tests: string[] }): JSX.Element {
  return (
    <li className="py-2" data-testid="privacy-claim">
      {/* The app's disclosure: a button an accessibility press opens. A
          long line wraps beside its chevron, both at the top. */}
      <Disclosure summary={<span className="text-body text-ink">{text}</span>} summaryClassName="items-start">
        <div className="ml-5 mt-1.5 flex flex-col gap-1 text-meta text-muted" data-testid="privacy-tests">
          <span>{tests.length === 1 ? "Checked by this test:" : `Checked by these ${tests.length} tests:`}</span>
          <ul className="flex flex-col gap-0.5">
            {tests.map((reference) => {
              const [path, name] = reference.split("::");
              return (
                <li key={reference}>
                  <OutLink to={{ kind: "source", id: path! }} className="font-mono text-label">
                    {name}
                  </OutLink>
                  <span className="text-muted"> · {path}</span>
                </li>
              );
            })}
          </ul>
        </div>
      </Disclosure>
    </li>
  );
}

/** Every line of what AI Juggler reads, changes and sends, each with the
 * tests that check it; the tools' terms; the way to report a line that
 * isn't true. It lives in Settings › Privacy (one place, the review of
 * 0.1.4); `PrivacyScreen` titles it on its own. */
export function PrivacyClaims(): JSX.Element {
  const tools = useTools().filter((tool) => tool.terms !== null);
  return (
    <div className="flex flex-col gap-7" data-testid="privacy-page">
      <p className="px-1 text-meta text-ink-2">{claims.checked}</p>
      {claims.groups.map((group) => (
        <Section key={group.id} id={group.id} title={group.title}>
          {group.claims.map((claim) => (
            <ClaimRow key={claim.id} text={claim.text} tests={claim.tests} />
          ))}
        </Section>
      ))}
      {tools.length > 0 && (
        // AJ-E1548 R11 (PAT-SER-7): never shown open; the user opens it.
        <Section id="terms" title="Your accounts and the tools' terms">
          <li className="py-2.5">
            <Disclosure summary={<span className="font-medium">{PROVIDERS_TERMS}</span>} testId="privacy-terms-disclosure">
              <ul className="mt-2 flex flex-col">
                {tools.map((tool) => (
                  <li key={tool.id} className="flex items-start gap-2.5 border-t border-hairline/60 py-2.5 text-body first:border-t-0" data-testid="privacy-terms-row">
                    <ToolMark tool={tool.id} size={16} className="mt-0.5 shrink-0 text-muted" />
                    <span className="flex flex-col gap-0.5">
                      <span className="text-ink">{tool.terms!.accounts}</span>
                      <span className="text-meta text-muted">
                        <OutLink to={{ kind: "terms", id: tool.id }}>{tool.terms!.name} ↗</OutLink>{" "}
                        · checked {checkedWords(tool.terms!.checked)}
                      </span>
                      {tool.runtime?.terms_note && <span className="text-xs text-muted" data-testid="privacy-runtime-note">{tool.runtime.terms_note}</span>}
                    </span>
                  </li>
                ))}
              </ul>
            </Disclosure>
          </li>
        </Section>
      )}
      <p className="px-1 text-meta text-ink-2">
        Found a line that isn't true? Please <OutLink to={{ kind: "report" }}>report it privately</OutLink>: it's a security bug.
      </p>
    </div>
  );
}

export function PrivacyScreen(): JSX.Element {
  return (
    <div className="mx-auto flex w-full max-w-[1040px] flex-col gap-5 pb-10">
      <h1 className="text-title text-ink">Privacy</h1>
      <PrivacyClaims />
    </div>
  );
}
