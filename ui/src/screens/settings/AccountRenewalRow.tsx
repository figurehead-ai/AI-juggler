/**
 * D-62 (AJ-E3202 req. 4) — Settings › Accounts › Renewal dates, one row
 * per Account: its renewal is set once there for every App on it. Where
 * its Apps said different dates, the row says so and opens the Account's
 * Settings to choose (asked once, with what it changes).
 */
import { useState, type JSX } from "react";
import { Button } from "../../components/primitives";
import { DateField, RowChip } from "../../components/controls";
import { revertedWords } from "../../lib/optimistic";
import { openAccount } from "../../lib/accounts-page";
import { subscriptionsSetTerm } from "../../lib/ipc/subscriptions";
import { accountName, staleSubscriptions, type SubscriptionInfo } from "../../lib/subscriptions";
import { accountAppsNow } from "../../lib/account-items";
import { IconCalendar } from "../../components/icons-controls";
import { IconInfo } from "../../components/icons-actions";

export function AccountRenewalRow({ sub, onChanged, name: listed }: { sub: SubscriptionInfo; onChanged: () => void; /** Its name as its list tells twins apart (F3). */ name?: string }): JSX.Element {
  // Its Apps by the one rule (rc22, A3); unknown while they're read.
  const appCount = accountAppsNow(null, sub, new Set(sub.profiles.map((profile) => profile.id)))?.ids.length ?? null;
  const [date, setDate] = useState(sub.renewal_date ?? "");
  const [error, setError] = useState<string | null>(null);
  const name = listed ?? accountName(sub);
  const id = `settings-renewal-${sub.key}`;
  const commit = (next: string | null) => {
    setError(null);
    const previous = sub.renewal_date ?? "";
    void subscriptionsSetTerm(sub.account_id!, "renewal", next).then(
      () => {
        staleSubscriptions();
        onChanged();
      },
      (cause) => {
        setDate(previous);
        setError(revertedWords(cause));
      },
    );
  };
  const choose = sub.differs.includes("renewal");
  return (
    // AJ-E1558 (D-126): the row's chip, the accent's soft step once a date is set.
    <div className="flex flex-wrap items-center gap-3 px-3 py-2" data-testid="settings-renewal" data-account-id={sub.account_id}>
      <RowChip icon={IconCalendar} on={date !== ""} />
      {choose ? (
        <span className="min-w-44 text-body font-medium text-ink">{name}</span>
      ) : (
        <label htmlFor={id} className="min-w-44 text-body font-medium text-ink">
          {name}
        </label>
      )}
      {choose ? (
        <>
          {/* AJ-E3612 (D-117, COL-4): a choice to make some day, no work
              waits on it: a note (L1), its glyph quiet, never amber. */}
          <span className="flex items-center gap-1.5 text-label text-ink-2" data-level={1} data-testid="settings-renewal-differs">
            <IconInfo aria-hidden="true" width={14} height={14} className="shrink-0 text-muted" />
            Its apps have different dates
          </span>
          <Button size="sm" variant="secondary" onClick={() => openAccount(sub.account_id!, "settings")} data-testid="settings-renewal-choose">
            Choose one…{" "}<span className="sr-only">the renewal date for {name}</span>
          </Button>
        </>
      ) : (
        <>
          {/* A8: saved whole, on commit; unset reads "Not set", never today. */}
          <DateField
            id={id}
            value={date || null}
            onCommit={(next) => {
              setDate(next ?? "");
              commit(next);
            }}
            size="sm"
            className="w-32"
          />
          {date ? (
            <Button size="sm" variant="secondary" onClick={() => commit(null)}>
              Clear{" "}<span className="sr-only">the renewal date for {name}</span>
            </Button>
          ) : (
            <span className="text-label text-muted">Not set: no renewal reminders</span>
          )}
          {appCount !== null && appCount > 1 && <span className="text-label text-muted">for its {appCount} apps</span>}
        </>
      )}
      {error && (
        <span className="text-label text-danger" role="alert">
          {error}
        </span>
      )}
    </div>
  );
}
