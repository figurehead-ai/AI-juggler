/**
 * AJ-E1002 — launching a second Instance into a project another one is
 * already working in. The safe choice is the default: its own git
 * worktree on a `juggler/<id>` branch, at a path shown (and editable)
 * before anything is created. Sharing the checkout is the explicit
 * opt-out and says what it risks. A non-git project says isolation is
 * unavailable and offers no fake alternative. One dialog serves every
 * launch entry point (the bridge's `launchSession` raises it).
 */
import { useEffect, useRef, useState, useSyncExternalStore, type JSX } from "react";
import { ISOLATION_OFFER_EVENT, type IsolationDecision, type IsolationOfferRequest } from "../lib/ipc/launch";
import { RadioCard, RadioCards } from "./controls";
import { Alert } from "./Alert";
import { RecommendedTag } from "./Pill";
import { LogoTile } from "./ToolLogo";
import { IconFork, IconGitBranch } from "./icons";
import { IconFolderOpen } from "./icons-actions";
import { Button } from "./primitives";
import { sessionsInWords } from "../lib/session-titles";
import { DialogFrame, DialogOverlay, TABBABLE, wrapTab } from "./DialogFrame";

/** AJ-E2314 L7 (the 0.5.0 re-walk, DW1): whether the offer is up. The
 * New session sheet that started the launch steps out of sight while it
 * is, so the offer is the one dialog on screen (it showed the sheet
 * dimmed behind it, two dialogs at once), and comes back after a Cancel. */
let offerShown = false;
const watchers = new Set<() => void>();
function showOffer(shown: boolean): void {
  if (offerShown === shown) return;
  offerShown = shown;
  for (const watcher of watchers) watcher();
}
export function useIsolationOfferShown(): boolean {
  return useSyncExternalStore(
    (watcher) => {
      watchers.add(watcher);
      return () => void watchers.delete(watcher);
    },
    () => offerShown,
  );
}

/** The offer is up, read in a handler set once (the sheet's Tab keeps
 * out of the offer's way). */
export function isolationOfferShown(): boolean {
  return offerShown;
}

export function IsolationOfferDialog(): JSX.Element | null {
  const [request, setRequest] = useState<IsolationOfferRequest | null>(null);
  const [choice, setChoice] = useState<"worktree" | "shared">("worktree");
  const [path, setPath] = useState("");
  const dialogRef = useRef<HTMLDivElement | null>(null);

  useEffect(() => {
    const onRequest = (event: Event) => {
      const detail = (event as CustomEvent<IsolationOfferRequest & { claimed?: boolean }>).detail;
      detail.claimed = true;
      setChoice(detail.offer.available ? "worktree" : "shared");
      setPath(detail.offer.proposed_path ?? "");
      setRequest(detail);
    };
    window.addEventListener(ISOLATION_OFFER_EVENT, onRequest);
    return () => window.removeEventListener(ISOLATION_OFFER_EVENT, onRequest);
  }, []);

  useEffect(() => {
    showOffer(request !== null);
    return () => showOffer(false);
  }, [request]);

  const decide = (decision: IsolationDecision) => {
    request?.resolve(decision);
    setRequest(null);
  };

  useEffect(() => {
    if (!request) return;
    const node = dialogRef.current;
    node?.querySelector<HTMLElement>("input:checked, button")?.focus();
    const onKey = (event: KeyboardEvent) => {
      if (event.key === "Escape") {
        event.preventDefault();
        decide({ kind: "cancel" });
      }
      if (event.key === "Tab" && node) wrapTab(event, node, TABBABLE);
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, [request]);

  if (!request) return null;
  const { offer } = request;
  const others = sessionsInWords(offer.in_use);
  const go = () =>
    choice === "worktree" && offer.proposed_branch
      ? decide({ kind: "worktree", path: path.trim(), branch: offer.proposed_branch })
      : decide({ kind: "shared" });
  const ready = choice === "shared" || path.trim().length > 0;
  // AJ-E3619 rank 11 (D-126 batch 2): the dialog anatomy (icon tile,
  // title, who's there), the two ways as RadioCards with icons, the own
  // worktree recommended; its folder a labelled field under the cards (a
  // card is one control, so no field inside it); sharing chosen brings
  // the risk as a needs-you Alert, not grey words (ALR-1). Without git
  // the worktree card is hidden and the one way left is stated (D-127).
  return (
    // Above the sheet that started the launch (z-60, as the Fleet prompt).
    <DialogOverlay className="fixed inset-0 z-[60] flex items-center justify-center bg-black/60 p-4 backdrop-blur-sm">
      <DialogFrame
        frameRef={dialogRef}
        role="dialog"
        aria-modal="true"
        aria-labelledby="isolation-title"
        data-testid="isolation-offer"
        size="M"
        className="w-full rounded-card border border-hairline bg-surface shadow-dialog"
        headerClassName="px-5 pt-5 pb-1"
        bodyClassName="flex flex-col gap-4 px-5 pt-3 pb-4"
        footerClassName="flex flex-wrap items-center justify-end gap-2 px-5 py-3"
        header={
          <div className="flex items-start gap-3">
            <LogoTile icon={IconGitBranch} size={40} on />
            <div className="flex min-w-0 flex-col">
              <h3 id="isolation-title" className="type-section">
                {offer.project_name} is busy
              </h3>
              <p className="type-help mt-0.5">
                {others} {offer.in_use.length === 1 ? "is" : "are"} already working in it. Where should this session work?
              </p>
            </div>
          </div>
        }
        footer={
          <>
            <Button variant="ghost" onClick={() => decide({ kind: "cancel" })} data-testid="isolation-cancel">
              Cancel
            </Button>
            <Button variant="primary" disabled={!ready} onClick={go} data-testid="isolation-go">
              {choice === "worktree" ? "Make the worktree and start" : "Start in the shared checkout"}
            </Button>
          </>
        }
      >
        {offer.available ? (
          <RadioCards label="Where this session works" value={choice} onChange={(next) => setChoice(next === "shared" ? "shared" : "worktree")}>
            <RadioCard
              value="worktree"
              align="start"
              logo={<LogoTile icon={IconFork} size={40} on={choice === "worktree"} />}
              title="Its own worktree"
              sub={`A separate checkout on a new branch, ${offer.proposed_branch}${offer.base_branch ? ` from ${offer.base_branch}` : ""}. Neither session can overwrite the other's files.`}
              testId="isolation-worktree"
            >
              <span className="mt-1.5 flex">
                <RecommendedTag />
              </span>
            </RadioCard>
            <RadioCard
              value="shared"
              align="start"
              logo={<LogoTile icon={IconFolderOpen} size={40} on={choice === "shared"} />}
              title="Share the checkout"
              sub="Both sessions work in the same files."
              testId="isolation-shared"
            />
          </RadioCards>
        ) : (
          <p className="text-body text-ink-2" data-testid="isolation-unavailable">
            {offer.unavailable_reason}, so it can't have a worktree of its own. It starts in the same files.
          </p>
        )}
        {offer.available && choice === "worktree" && (
          <label className="flex flex-col gap-1.5">
            <span className="text-meta font-medium text-ink">Worktree folder</span>
            <span className="text-meta text-muted">Made when you start; nothing is created before.</span>
            <input
              autoCorrect="off"
              autoCapitalize="off"
              spellCheck={false}
              type="text"
              value={path}
              onChange={(event) => setPath(event.target.value)}
              className="h-9 rounded-[10px] bg-control px-3 font-mono text-meta text-ink outline-none inset-ring-1 inset-ring-frame focus:inset-ring-focus focus:ring-4 focus:ring-accent-soft"
              data-testid="isolation-path"
              aria-label="Worktree folder"
            />
          </label>
        )}
        {choice === "shared" && (
          <Alert level="needs-you" title="Either session can overwrite the other's work." testId="isolation-risk">
            Neither sees the other's unsaved edits. Commit often, or pick its own worktree.
          </Alert>
        )}
      </DialogFrame>
    </DialogOverlay>
  );
}
