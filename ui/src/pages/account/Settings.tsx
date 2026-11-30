/**
 * A profile's settings (moved from its Overview's first screen in 0.1.5:
 * limits and usage lead there): plan and renewal, the flat fee, the two
 * tidy-up opt-ins and the live preview, grouped like the Settings panes.
 */
import { useEffect, useState } from "react";
import { Section } from "../../components/charts/ChartCard";
import { IconSettings } from "../../components/usage/controls";
import { Button, Chip } from "../../components/primitives";
import { PaneSection, SwitchRow } from "../../screens/settings/parts";
import { RenewalChip } from "../../components/RenewalChip";
import { accountSetFee } from "../../lib/ipc/accounts";
import type { AccountInfo } from "../../types/generated/AccountInfo";
import { renewalLabel } from "../../lib/renewal";
import { DateField } from "../../components/controls";
import { IconWindow } from "../../components/icons-places";
import { IconBroom } from "../../components/icons-actions";
import { IconRestart } from "../../components/icons-settings";

/** `termsOnAccount`: its plan, renewal and fee are its Account's (D-62),
 * shown and set there, so they aren't here. */
export function AccountSettingsSection({ account, now, termsOnAccount = false }: { account: AccountInfo; now: number; termsOnAccount?: boolean }) {
  // AJ-E3619 (D-126 batch 1, rank 7): the page's own pattern, as Name
  // and Where it shows above: a section heading each, switch rows for
  // what takes effect at once (TGL-1), one line of why per row, and the
  // rules as one footer line with Learn more instead of a paragraph.
  // "Its newest session · limit resets in…" leaves Settings (the
  // coordinator's ruling on R7): a reading, not a setting; the App's
  // Overview says when each window resets (AccountLimits).
  return (
    <div className="flex flex-col gap-grid" data-testid="account-settings">
      {!termsOnAccount && <PlanSection account={account} now={now} />}
      <PaneSection
        id="app-tidy"
        title="Tidying up"
        footer={
          <>
            Shells, MCP servers and databases are never touched, and every stop is logged.
          </>
        }
      >
        <TierToggles accountId={account.id} initial={account.cleanup_opt_in} explain={false} />
      </PaneSection>
      <PaneSection id="app-desktop" title="Desktop sessions">
        <PreviewRow account={account} />
      </PaneSection>
    </div>
  );
}

/** A switch's state from a row that may lack the field (a fixture, an
 * older row): off, never unset (axe aria-required-attr). */
const switchedOn = (value: boolean | undefined): boolean => value ?? false;

/** AJ-E3619: the live preview opt-in as a switch row (it takes effect at once). */
function PreviewRow({ account }: { account: AccountInfo }) {
  const [on, setOn] = useState(switchedOn(account.preview_opt_in));
  return (
    <SwitchRow
      icon={IconWindow}
      title="Live preview of desktop sessions"
      description="A small live picture of each session's window on its page. The system asks to let AI Juggler record the screen first."
      checked={on}
      testId="account-preview-toggle"
      onChange={(optIn) => {
        setOn(optIn);
        void import("../../lib/ipc/desktop").then((bridge) => bridge.accountSetPreviewOptIn(account.id, optIn).catch(() => setOn(!optIn)));
      }}
    />
  );
}

/** The plan and renewal, where its Account doesn't hold them (unchanged). */
function PlanSection({ account, now }: { account: AccountInfo; now: number }) {
  const label = renewalLabel(account.renewal_date, now);
  return (
    <Section title="Settings" icon={<IconSettings />} sub="for this app" testId="account-plan">
        <dl className="grid grid-cols-1 gap-x-8 gap-y-4 text-body @min-[700px]:grid-cols-2">
            <div className="flex flex-col gap-1.5">
              <dt className="text-meta font-semibold text-ink">Plan and renewal</dt>
              <dd className="flex flex-col gap-2 text-meta">
                <span className="flex flex-wrap items-center gap-2">
                  <Chip tone="success">signed in</Chip>
                  <span className="text-muted">
                    plan: <span className="text-ink">{account.plan ?? "unknown"}</span>
                  </span>
                </span>
                <span data-testid="account-renewal" className="flex flex-wrap items-center gap-1.5">
                  {account.renewal_date === null ? (
                    <span className="text-muted">Expiry: unknown</span>
                  ) : label?.tier === "warning" || label?.tier === "danger" ? (
                    // H35: a renewal is a note (L1): the one quiet chip, never amber or red.
                    <RenewalChip renewal={label} />
                  ) : (
                    <span className="text-muted">{label?.text ?? "Expiry: unknown"}</span>
                  )}
                </span>
                <RenewalEditor account={account} />
                <FeeEditor account={account} />
              </dd>
            </div>
        </dl>
      </Section>
  );
}

/** AJ-E610/E609: the user-entered flat fee behind the dual view's
 * ratio — explicit save only; no plan-tier inference ever writes it. */
function FeeEditor({ account }: { account: AccountInfo }) {
  const [fee, setFee] = useState("");
  const [status, setStatus] = useState("");
  useEffect(() => {
    setFee(localStorage.getItem(`aij.fee.${account.id}`) ?? "");
  }, [account.id]);
  return (
    <span className="flex items-center gap-1.5" data-testid="fee-editor">
      <label className="text-meta text-muted" htmlFor={`fee-${account.id}`}>
        Flat fee $/mo
      </label>
      <input autoCorrect="off" autoCapitalize="off" spellCheck={false}
        id={`fee-${account.id}`}
        aria-label="Flat fee, dollars a month"
        value={fee}
        onChange={(event) => setFee(event.target.value)}
        placeholder="e.g. 200"
        inputMode="decimal"
        className="w-16 rounded border border-hairline bg-canvas px-1.5 py-0.5 text-meta text-ink outline-none focus:border-accent/50"
      />
      <button
        type="button"
        className="text-meta underline focus:outline-none focus:ring-2 focus:ring-accent"
        onClick={() => {
          const parsed = fee.trim() === "" ? null : Number.parseFloat(fee);
          if (parsed !== null && Number.isNaN(parsed)) {
            setStatus("enter a number");
            return;
          }
          localStorage.setItem(`aij.fee.${account.id}`, fee.trim());
          void accountSetFee(account.id, parsed).then(
            () => setStatus("saved"),
            () => setStatus("save failed"),
          );
        }}
      >
        save
      </button>
      {status && (
        <span role="status" className="text-label text-muted">
          {status}
        </span>
      )}
    </span>
  );
}


/// The `Renewal date (optional)` editor (AJ-E411 Req.4): date input +
/// Clear, helper text `Entered by you - AI Juggler does not read billing`,
/// on the account's own page.
function RenewalEditor({ account }: { account: AccountInfo }) {
  const commit = (next: string | null) => {
    void import("../../lib/ipc/accounts")
      .then((bridge) => bridge.accountSetRenewal(account.id, next))
      .catch(() => {
        /* invalid input is rejected server-side; the next list refresh restores truth */
      });
  };
  return (
    <span className="flex flex-wrap items-center gap-1.5 text-meta" data-testid="renewal-editor">
      <label htmlFor={`renewal-${account.id}`} className="text-muted">
        Renewal date (optional)
      </label>
      {/* A8: saved whole, on commit; unset reads "Not set", never today. */}
      <DateField id={`renewal-${account.id}`} value={account.renewal_date ?? null} onCommit={commit} className="w-36" />
      <Button
        size="sm"
        variant="secondary"
        onClick={() => commit(null)}
        disabled={account.renewal_date === null}
      >
        Clear
      </Button>
      <span className="text-label text-muted">Entered by you - AI Juggler does not read billing</span>
    </span>
  );
}


/**
 * AJ-E508 (D-08): the Account launch-settings area's per-tier
 * opt-ins — TWO separate toggles with the exact labels, both off by
 * default, never bundled (ADR-0010's amendment). Deliberately
 * mouse-only (no shortcut could enable automation).
 */
/** `explain` (default on) adds the D-08 rules under the toggles; a list
 * of Accounts that states them once turns it off. */
export function TierToggles(props: { accountId: string; initial: boolean; explain?: boolean }) {
  const [tiers, setTiers] = useState({ tier1: props.initial, tier2: false });
  const [loaded, setLoaded] = useState(false);
  // The tier table is the source of truth (the account row only
  // mirrors Tier 1 for older readers).
  useEffect(() => {
    let alive = true;
    import("../../lib/ipc/cleanup")
      .then((bridge) => bridge.cleanupTiersGet(props.accountId))
      .then((settings) => {
        if (alive) {
          setTiers({ tier1: settings.tier1_opt_in, tier2: settings.tier2_opt_in });
          setLoaded(true);
        }
      })
      .catch(() => {
        /* keep the both-off default on failure — never a silent opt-in */
      });
    return () => {
      alive = false;
    };
  }, [props.accountId]);
  const set = (tier: "tier1" | "tier2", value: boolean) => {
    setTiers((current) => ({ ...current, [tier]: value }));
    void import("../../lib/ipc/cleanup")
      .then((bridge) =>
        bridge.cleanupTiersSet(
          props.accountId,
          tier === "tier1" ? value : tiers.tier1,
          tier === "tier2" ? value : tiers.tier2,
        ),
      )
      .catch(() => {
        /* the checkboxes re-read on the next mount */
      });
  };
  return (
    // AJ-E1558 (D-126): the kit's rows, each with its icon chip (the
    // accent's soft step while on); the whole row is the checkbox's label.
    // AJ-E3619 (D-126 batch 1, rank 7): switch rows (each takes effect at
    // once, TGL-1), the D-08 rules split into each row's one line of why.
    <>
      <SwitchRow
        icon={IconBroom}
        title="Automatically tidy left-behind dev servers"
        description="Only verified dev servers and watchers this app left after a clean exit."
        checked={switchedOn(tiers.tier1)}
        disabled={!loaded}
        testId="account-cleanup-toggle"
        onChange={(on) => set("tier1", on)}
      />
      <SwitchRow
        icon={IconRestart}
        title="Also tidy after a crash (with notification)"
        description="Waits 5 minutes first, with an Undo window."
        checked={switchedOn(tiers.tier2)}
        disabled={!loaded}
        testId="account-tier2-toggle"
        onChange={(on) => set("tier2", on)}
      />
      {props.explain !== false && <li className="px-3 pb-1 text-meta text-ink-2">Both are off until you turn them on. Shells, MCP servers and databases are never touched, and every stop is logged.</li>}
    </>
  );
}
