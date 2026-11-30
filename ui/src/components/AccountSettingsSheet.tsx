/**
 * AJ-E1508: an account's "Copy settings from…": the usual settings of
 * another account of the same tool (its MCP servers, permissions, status
 * line, plugins), for an account brought in as a copy or any account
 * later. Each is ticked when it can be set up; what the account has of
 * its own is never replaced. Credentials, history and caches never come
 * with it. Every set-up can be undone here or in Settings.
 */
import { useEffect, useState, type JSX } from "react";
import { Modal } from "./form";
import { Button } from "./primitives";
import { SwitchSetupList, SwitchSetupResults } from "./SwitchSetupList";
import { accountsList } from "../lib/ipc/accounts";
import { errorText } from "../lib/bridge";
import type { AccountInfo } from "../types/generated/AccountInfo";
import { accountSettingsApply, accountSettingsCheck } from "../lib/ipc/accountSettings";
import type { AppliedInfo, SetupCheckInfo } from "../lib/ipc/switchSetup";
import { PickRow, Picker } from "./controls";
import { IconShield } from "./icons";
import { IconCopy, IconReplay } from "./icons-actions";
import { Fact, FactPanel } from "./FactPanel";
import { Section } from "./Section";
import { ToolLogo } from "./ToolLogo";
import { providerDisplayName } from "../lib/providers";
import { useSuggested } from "../lib/suggested";

export function AccountSettingsSheet({
  account,
  onClose,
}: {
  account: AccountInfo;
  onClose: (copied: number) => void;
}): JSX.Element {
  const [sources, setSources] = useState<AccountInfo[] | null>(null);
  const [chosen, setChosen] = useState<string | null>(null);
  const [check, setCheck] = useState<SetupCheckInfo | null>(null);
  const [picked, setPicked] = useState<Set<string>>(new Set());
  const [results, setResults] = useState<AppliedInfo[] | null>(null);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const source = chosen ?? sources?.[0]?.id ?? null;
  const suggested = useSuggested("folder", sources?.map((row) => row.id) ?? []);

  useEffect(() => {
    accountsList().then(
      (rows) => setSources(rows.filter((row) => row.provider === account.provider && row.id !== account.id)),
      (cause) => setError(errorText(cause)),
    );
  }, [account.id, account.provider]);

  useEffect(() => {
    if (!source) return;
    let alive = true;
    setCheck(null);
    setPicked(new Set());
    setError(null);
    accountSettingsCheck(account.id, source).then(
      (next) => {
        if (!alive) return;
        setCheck(next);
        setPicked(new Set(next.offers.filter((offer) => offer.suggested).map((offer) => offer.id)));
      },
      (cause) => alive && setError(errorText(cause)),
    );
    return () => {
      alive = false;
    };
  }, [account.id, source]);

  const toggle = (id: string) =>
    setPicked((current) => {
      const next = new Set(current);
      if (next.has(id)) next.delete(id);
      else next.add(id);
      return next;
    });
  const apply = async () => {
    if (!source) return;
    setBusy(true);
    setError(null);
    try {
      setResults(await accountSettingsApply(account.id, source, [...picked]));
    } catch (cause) {
      setError(errorText(cause));
    } finally {
      setBusy(false);
    }
  };
  const copied = results?.filter((result) => result.record !== null).length ?? 0;
  const name = sources?.find((row) => row.id === source)?.label ?? "";

  return (
    <Modal title={`Copy settings into ${account.label}`} logo={<ToolLogo tool={account.provider} kind="cli" size={40} />} subtitle={`From another ${providerDisplayName(account.provider)} app; you choose what comes along`} onClose={() => onClose(copied)} wide testId="account-settings"
      footer={
        <>
            {results ? (
              <Button variant="primary" onClick={() => onClose(copied)} data-autofocus>
                Done
              </Button>
            ) : sources !== null && sources.length === 0 ? (
              <Button variant="primary" onClick={() => onClose(0)}>
                Close
              </Button>
            ) : (
              <>
                <Button variant="ghost" onClick={() => onClose(0)}>
                  Cancel
                </Button>
                <Button
                  variant="primary"
                  disabled={busy || picked.size === 0 || check === null}
                  onClick={() => void apply()}
                  data-testid="account-settings-apply"
                >
                  {busy ? "Copying…" : picked.size === 1 ? "Copy 1 setting" : `Copy ${picked.size} settings`}
                </Button>
              </>
            )}
        </>
      }
    >
      <div className="flex max-h-[70vh] flex-col gap-4 overflow-y-auto pr-1 text-body">
        {sources !== null && sources.length === 0 && (
          <p className="text-ink-2">There's no other app of this tool to copy from.</p>
        )}
        {sources !== null && sources.length > 0 && !results && (
          <>
            <PickRow icon={<ToolLogo tool={account.provider} kind="cli" size={24} />} className="-mx-3">
              <span>From</span>
              {sources.length > 1 ? (
                <Picker
                  size="sm"
                  value={source ?? ""}
                  onChange={(value) => setChosen(value)}
                  ariaLabel="App to copy the settings from"
                  groups={suggested}
                  options={sources.map((row) => ({ value: row.id, label: row.label }))}
                />
              ) : (
                <span className="font-medium text-ink">{name}</span>
              )}
            </PickRow>
            {check === null && !error && <p className="text-meta text-ink-2">Reading what {name} has…</p>}
            {check && check.offers.length === 0 && (
              <p className="text-meta text-ink-2">
                {account.label} already has everything {name} has to copy: its MCP servers, permissions and status line.
              </p>
            )}
            {/* Named by this account, whatever the check calls it. */}
            {check && check.offers.length > 0 && (
              <Section title="What to copy" help={`${check.offers.length} things ${name} has that ${account.label} doesn't`}>
                <SwitchSetupList check={{ ...check, to: account.label }} picked={picked} onToggle={toggle} bare />
              </Section>
            )}
            {/* AJ-E3619 (D-126 batch 1, rank 6): what a tick does, live
                (PAT-SER-5), on the tinted summary panel. */}
            {check && check.offers.length > 0 && (
              <FactPanel label="What happens">
                <Fact icon={IconCopy} label="Copies">
                  {picked.size === 0
                    ? "Nothing yet: tick what to copy"
                    : `${check.offers.filter((offer) => picked.has(offer.id)).map((offer) => offer.name).join(", ")}, into ${account.label}'s own folder`}
                </Fact>
                <Fact icon={IconShield} label="Never">
                  Its sign-in, history or caches; nothing {account.label} has is replaced
                </Fact>
                <Fact icon={IconReplay} label="Undo">
                  Each one, here or in Settings, while it's unchanged
                </Fact>
              </FactPanel>
            )}
          </>
        )}
        {results && <SwitchSetupResults target={account.label} results={results} />}
        {error && (
          <p className="text-label text-danger" role="alert">
            {error}
          </p>
        )}
      </div>
    </Modal>
  );
}
