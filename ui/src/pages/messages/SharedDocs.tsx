/**
 * E18 (AJ-E1804) — the documents agents shared with a pool: who shared
 * each, when, and what redaction found in it, said as packs say it (the
 * same "withheld" words). Opening one shows its text as stored, read-only.
 * Twenty at a time. 0.5.5 J20 (S8): read through the shared windowed
 * list (only the documents in view drawn, at most 10 pages kept).
 */
import { useCallback, useEffect, useState, type JSX } from "react";
import { Button } from "../../components/primitives";
import { errorText } from "../../lib/bridge";
import { usePagedState } from "../../lib/paged-state";
import { useWindowedPages, type PageRequest } from "../../lib/paged";
import { WindowedList } from "../../components/WindowedList";
import { LoadingState } from "../../components/LoadingState";
import { ago } from "../../lib/time-words";
import { messagesDoc, messagesDocs, onMessagesChanged, type DocContent, type DocInfo } from "../../lib/ipc/messages";
import { byteSize } from "../../lib/compact";

/** What was found in a doc and how it was treated. */
export function withheldWords(doc: DocInfo): string {
  if (doc.withheld.length === 0) return "No secrets found";
  const one = (what: string) => (what.endsWith("s") ? what.slice(0, -1) : what);
  const found = doc.withheld.map((item) => `${item.count} ${item.count === 1 ? one(item.what) : item.what}`).join(", ");
  return doc.policy === "keep" ? `${found} kept, as you chose` : `${found} withheld`;
}

export function SharedDocs({ poolId, now }: { poolId: string; now: number }): JSX.Element {
  const [open, setOpen] = useState<DocContent | null>(null);
  const [error, setError] = useState<string | null>(null);
  const fetchPage = useCallback((request: PageRequest) => messagesDocs(poolId, request.cursor).then((page) => ({ items: page.docs, next_cursor: page.next, total: null })), [poolId]);
  const docs = useWindowedPages<DocInfo>(`messages-docs:${poolId}`, fetchPage, { pageSize: 20, keyOf: (doc) => doc.id });
  // AJ-E1552: the list's read failure, and its Retry.
  const list = usePagedState(docs, "the shared documents");
  const { refresh } = docs;
  useEffect(() => onMessagesChanged(refresh), [refresh]);
  const show = (doc: DocInfo) =>
    void messagesDoc(poolId, doc.id).then(
      (content) => setOpen(content),
      (cause) => setError(errorText(cause)),
    );
  return (
    <section className="flex flex-col gap-3" aria-labelledby={`docs-${poolId}`} data-testid="shared-docs">
      <h3 id={`docs-${poolId}`} className="text-body font-semibold text-ink">
        Shared documents
      </h3>
      <LoadingState
        state={list.state}
        slow={list.slow}
        what="the shared documents"
        skeleton={<output className="h-10 rounded-lg bg-skeleton motion-safe:animate-pulse" aria-label="Loading the documents" data-testid="shared-docs-skeleton" />}
        empty={
          <p className="text-meta text-ink-2" data-testid="shared-docs-empty">
            None yet. When an agent shares a document with this pool, it shows here, with any secrets handled as you chose for handovers.
          </p>
        }
        onRetry={docs.refresh}
      >
        <WindowedList
          list={docs}
          keyOf={(doc) => doc.id}
          label="Shared documents"
          empty={null}
          rowHeight={58}
          maxHeight="min(28rem, 60vh)"
          testId="shared-docs-list"
          renderRow={(doc) => (
            <div className="flex flex-wrap items-center gap-3 px-3 py-2.5" data-testid="shared-doc">
              <div className="flex min-w-0 flex-1 flex-col gap-0.5">
                <span className="truncate font-mono text-meta text-ink">{doc.name}</span>
                <span className="text-label text-muted">
                  {doc.shared_by} · {ago(doc.at_ms, now)} ago · {byteSize(doc.size_bytes)}
                </span>
              </div>
              <span className={"text-label " + (doc.withheld.length > 0 && doc.policy !== "keep" ? "text-ink" : "text-muted")} data-testid="shared-doc-withheld">
                {withheldWords(doc)}
              </span>
              <Button size="sm" variant="secondary" onClick={() => show(doc)} aria-expanded={open?.doc.id === doc.id}>
                Read
                <span className="sr-only"> {doc.name}</span>
              </Button>
            </div>
          )}
        />
      </LoadingState>
      {open && (
        <div className="flex flex-col gap-2 rounded-xl border border-hairline bg-surface-2/60 p-3" data-testid="shared-doc-text">
          <div className="flex items-center justify-between gap-2">
            <span className="text-meta text-ink">
              <span className="font-mono">{open.doc.name}</span> · {open.doc.policy_words}
            </span>
            <Button size="sm" variant="ghost" onClick={() => setOpen(null)}>
              Close
            </Button>
          </div>
          <pre className="max-h-80 overflow-auto whitespace-pre-wrap break-words rounded-lg bg-canvas p-3 font-mono text-meta leading-relaxed text-ink" tabIndex={0} aria-label={`${open.doc.name} (read-only)`}>
            {open.text}
          </pre>
        </div>
      )}
      {error && (
        <p role="alert" className="text-meta text-danger">
          {error}
        </p>
      )}
    </section>
  );
}
