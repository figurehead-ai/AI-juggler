/**
 * AJ-E1501 — managing an account from its card: rename it (and set its
 * plan), and remove it. Its own file, so Accounts stays a list (C.10).
 */
import { AccountSettingsSheet } from "../components/AccountSettingsSheet";
import { useState, type ReactNode } from "react";
import { Button } from "../components/primitives";
import { Field, Input, Modal } from "../components/form";
import { accountRemove, accountRename, accountSetDefault } from "../lib/ipc/accounts";
import { errorText } from "../lib/bridge";
import type { AccountInfo } from "../types/generated/AccountInfo";
import type { InstanceInfo } from "../types/generated/InstanceInfo";
import type { ActionHost } from "../lib/actions";
import { RadioCard, RadioCards } from "../components/controls";
import { cliAppName } from "../lib/app-name";
import { sessionNames, shortName } from "../lib/session-titles";
import { IconRemove, IconTrash } from "../components/icons-actions";
import { IconRename } from "../components/icons-actions";
// AJ-E3619 rank 25 (D-126 batch 4): the remove confirm's kit pieces.
import { Alert } from "../components/Alert";
import { Fact, FactPanel } from "../components/FactPanel";
import { Section } from "../components/Section";
import { LogoTile } from "../components/ToolLogo";
import { IconShield } from "../components/icons";
import { IconClock } from "../components/icons-menu";
import { IconFolder } from "../components/bot/bot-icons";

/** A home-relative path, for display. */
export function shortPath(path: string): string {
  return path.replace(/^\/Users\/[^/]+/, "~").replace(/^\/home\/[^/]+/, "~");
}

/** AJ-E1501: rename an account (and set its plan). A name another
 * account has is refused in words. */
export function RenameAccountModal({
  account,
  onClose,
  onDone,
}: {
  account: AccountInfo;
  onClose: () => void;
  /** `before`: the name when the sheet opened. */
  onDone: (renamed: AccountInfo, before: string) => Promise<void>;
}) {
  const [before] = useState(account.label);
  const [label, setLabel] = useState(account.label);
  const [plan, setPlan] = useState(account.plan ?? "");
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);
  return (
    <Modal icon={IconRename} title={`Rename ${cliAppName(account.provider, account.label)}`} onClose={onClose}
      footer={
        <>
            <Button size="sm" variant="ghost" onClick={onClose}>
              Cancel
            </Button>
            <Button size="sm" variant="primary" type="submit" form="accountmanage-form" disabled={busy || label.trim() === ""} data-testid="rename-account-save">
              {busy ? "Saving…" : "Save"}
            </Button>
        </>
      }
    >
      <form id="accountmanage-form"
        className="flex flex-col gap-4"
        data-testid="rename-account"
        onSubmit={async (event) => {
          event.preventDefault();
          setBusy(true);
          setError(null);
          try {
            await onDone(await accountRename(account.id, label, plan.trim() === "" ? null : plan), before);
          } catch (cause) {
            setError(errorText(cause));
            setBusy(false);
          }
        }}
      >
        <Field label="Name">
          <Input autoFocus value={label} onChange={(event) => setLabel(event.target.value)} data-testid="rename-account-label" maxLength={64} />
        </Field>
        <Field label="Plan (optional)" hint={account.subscription_id ? "Its account's plan, like Max or Pro: set once for every app on it." : "Shown beside the name, like Max or Pro."}>
          <Input value={plan} placeholder="Max" onChange={(event) => setPlan(event.target.value)} data-testid="rename-account-plan" />
        </Field>
        {error && (
          // 0.5.1 F86 (PAT-COLOR-2): the broken level's red mark, the words in ink.
          <p className="flex items-start gap-2 text-xs text-ink" role="alert" data-testid="rename-account-error">
            <span aria-hidden="true" className="level-mark mt-[3px]" data-level={3} />
            <span className="min-w-0">{error}</span>
          </p>
        )}
      </form>
    </Modal>
  );
}

const OPEN = ["starting", "running", "waiting_user", "stuck", "quota_blocked"];

/** How many open sessions the remove sheet names before "and N more". */
const OPEN_NAMES_SHOWN = 3;

/** "a", "a and b", "a, b and c". */
function listWords(names: readonly string[]): string {
  return names.length <= 1 ? (names[0] ?? "") : `${names.slice(0, -1).join(", ")} and ${names[names.length - 1]}`;
}

/** AJ-E1501: the remove sheet. An account used where it is: its folder
 * stays exactly as it is. A copy: keep its folder, or move it to the
 * Trash (never deleted). Open sessions keep it, named. */
export function RemoveAccountModal({
  account,
  sessions,
  onClose,
  onDone,
}: {
  account: AccountInfo;
  sessions: InstanceInfo[];
  onClose: () => void;
  onDone: (words: string) => Promise<void>;
}) {
  const [folder, setFolder] = useState<"keep" | "trash">("keep");
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const open = sessions.filter((session) => OPEN.includes(session.status));
  // 0.5.1 F86: each open session by its own name (the rail's one name,
  // told apart), never folded by branch: "3 sessions" names three. Past
  // three, "and 2 more" opens the rest in place.
  const [allNames, setAllNames] = useState(false);
  const named = sessionNames(open);
  const names = open.map((session) => named.get(session.id) ?? shortName(session));
  const shownNames = allNames || names.length <= OPEN_NAMES_SHOWN ? names : names.slice(0, OPEN_NAMES_SHOWN);
  const moreNames = names.length - shownNames.length;
  const where = account.import_source_path ? shortPath(account.import_source_path) : null;
  const app = cliAppName(account.provider, account.label);
  // AJ-E3619 rank 25 (D-126 batch 4): the rich-compact confirm (DLG-2,
  // PAT-DES-2): the action's tile, the App named with where its folder
  // is, open sessions as a needs-you Alert, the folder's two ways as
  // RadioCards with icons (Keep chosen: ring, fill and check), and a live
  // "What happens" panel: what is forgotten, what happens to the folder,
  // what stays. Cancel the ghost; the kit's red-tint danger button last,
  // naming what it does.
  const blocked = open.length > 0;
  return (
    <Modal
      logo={<LogoTile icon={IconRemove} size={40} />}
      title={`Remove ${app}?`}
      subtitle={where ? (account.in_place ? `Used where it is: ${where}` : `A copy of ${where}`) : "Its folder is in AI Juggler's data"}
      onClose={onClose}
      form
      footer={
        <>
          <Button variant="ghost" onClick={onClose}>
            {blocked ? "Close" : "Cancel"}
          </Button>
          {!blocked && (
            <Button
              variant="danger"
              disabled={busy}
              data-testid="remove-account-confirm"
              onClick={async () => {
                setBusy(true);
                setError(null);
                try {
                  const done = await accountRemove(account.id, folder);
                  await onDone(
                    done.folder === "trashed"
                      ? `Removed ${cliAppName(account.provider, done.label)}. Its folder is in the Trash.`
                      : done.folder === "kept"
                        ? `Removed ${cliAppName(account.provider, done.label)}. Its folder was kept.`
                        : `Removed ${cliAppName(account.provider, done.label)}. Your folder wasn't touched.`,
                  );
                } catch (cause) {
                  setError(errorText(cause));
                  setBusy(false);
                }
              }}
            >
              {busy ? "Removing…" : folder === "trash" && !account.in_place ? `Remove ${account.label}, folder to Trash` : `Remove ${account.label}`}
            </Button>
          )}
        </>
      }
    >
      <div className="flex flex-col gap-4" data-testid="remove-account" data-kind={account.in_place ? "in-place" : "copy"}>
        {blocked ? (
          <Alert level="needs-you" title={`${open.length === 1 ? "A session is" : `${open.length} sessions are`} running`} testId="remove-account-open">
            <span className="text-ink" data-testid="remove-account-open-names">
              {moreNames > 0 ? shownNames.join(", ") : listWords(shownNames)}
            </span>
            {moreNames > 0 && (
              <>
                {" and "}
                <button
                  type="button"
                  onClick={() => setAllNames(true)}
                  className="rounded text-accent-hi outline-none hover:underline focus-visible:ring-1 focus-visible:ring-accent/60"
                  data-testid="remove-account-open-more"
                >
                  {moreNames} more
                </button>
              </>
            )}
            . Stop {open.length === 1 ? "it" : "them"} first, then remove the app.
          </Alert>
        ) : (
          <>
            {!account.in_place && (
              <Section title="Its folder" help="The copy AI Juggler made">
                <RadioCards label="The app's folder" value={folder} onChange={(value) => setFolder(value === "trash" ? "trash" : "keep")} columns={2}>
                  <RadioCard value="keep" logo={<LogoTile icon={IconFolder} size={32} />} title="Keep the folder" sub="Stays in AI Juggler's data" testId="remove-folder-keep" />
                  <RadioCard value="trash" logo={<LogoTile icon={IconTrash} size={32} />} title="Move it to the Trash" sub="You can put it back from there" testId="remove-folder-trash" />
                </RadioCards>
              </Section>
            )}
            <FactPanel label="What happens">
              <Fact icon={IconRemove} label="Forgets">
                {app}, from the rail, Accounts and New session
              </Fact>
              <Fact icon={account.in_place ? IconFolder : folder === "trash" ? IconTrash : IconFolder} label="Its folder">
                {account.in_place ? "Stays exactly as it is: nothing in it is moved or changed" : folder === "trash" ? "Goes to the Trash" : "Stays in AI Juggler's data"}
              </Fact>
              {!account.in_place && where && (
                <Fact icon={IconShield} label="Original" tone="done">
                  {where} isn't touched
                </Fact>
              )}
              <Fact icon={IconClock} label="History" tone="done">
                Its past sessions stay, marked “removed app”
              </Fact>
            </FactPanel>
          </>
        )}
        {error && (
          <Alert level="broken" live="alert">
            {error}
          </Alert>
        )}
      </div>
    </Modal>
  );
}

/** AJ-E1537: an account's rename, default and remove, for every account
 * menu (the Accounts cards, the account page). `changed` says what
 * happened (or null) and refreshes; `failed` shows a refusal. */
export function useAccountManage({
  sessions,
  changed,
  failed,
}: {
  sessions: InstanceInfo[];
  changed: (words: string | null) => Promise<void> | void;
  failed: (message: string) => void;
}): { host: ActionHost; element: ReactNode } {
  const [renameFor, setRenameFor] = useState<AccountInfo | null>(null);
  const [removeFor, setRemoveFor] = useState<AccountInfo | null>(null);
  const [copyFor, setCopyFor] = useState<AccountInfo | null>(null);
  const host: ActionHost = {
    renameAccount: setRenameFor,
    copyAccountSettings: setCopyFor,
    removeAccount: setRemoveFor,
    toggleDefaultAccount: async (account) => {
      const wasDefault = account.is_default === true;
      try {
        await accountSetDefault(wasDefault ? null : account.id);
        await changed(
          wasDefault
            ? `${cliAppName(account.provider, account.label)} is no longer the default. New sessions start with the app you used last.`
            : `New sessions start with ${cliAppName(account.provider, account.label)}, unless a project picks its own.`,
        );
      } catch (cause) {
        failed(errorText(cause));
      }
    },
  };
  const element = (
    <>
      {renameFor && (
        <RenameAccountModal
          account={renameFor}
          onClose={() => setRenameFor(null)}
          onDone={async (renamed, before) => {
            setRenameFor(null);
            await changed(renamed.label !== before ? `Renamed to ${renamed.label}.` : null);
          }}
        />
      )}
      {copyFor && (
        <AccountSettingsSheet
          account={copyFor}
          onClose={async (copied) => {
            setCopyFor(null);
            if (copied > 0) await changed(copied === 1 ? `Copied 1 setting into ${cliAppName(copyFor.provider, copyFor.label)}.` : `Copied ${copied} settings into ${cliAppName(copyFor.provider, copyFor.label)}.`);
          }}
        />
      )}
      {removeFor && (
        <RemoveAccountModal
          account={removeFor}
          sessions={sessions.filter((session) => session.account_id === removeFor.id)}
          onClose={() => setRemoveFor(null)}
          onDone={async (words) => {
            setRemoveFor(null);
            await changed(words);
          }}
        />
      )}
    </>
  );
  return { host, element };
}
