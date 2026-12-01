/**
 * D-118 (AJ-E3702) — Home's activity feed over IPC: one page at a time,
 * newest first, narrowed by the window's filters (`feed_page`, the read
 * model in `features/feed`). In the preview, a stand-in keeps the same
 * rules over the preview's items (`preview/feed.ts`; the seam
 * `__AIJ_FEED__` seeds them), so galleries and the paging test page it
 * exactly as the backend does: never all at once.
 */
import { call, liveBackend as hasBackend } from "./transport";
import { previewHooks } from "../preview-hooks";
import type { Page, PageRequest } from "../paged";
import type { FeedFiltersInfo } from "../../types/generated/FeedFiltersInfo";
import type { FeedItemInfo } from "../../types/generated/FeedItemInfo";
import type { FeedPrInfo } from "../../types/generated/FeedPrInfo";

export type { FeedFiltersInfo, FeedItemInfo, FeedPrInfo };

/** Items in a page (D-118: 30). */
export const FEED_PAGE = 30;

/** One page of the feed past `request`'s cursor. */
export async function feedPage(request: PageRequest, filters: FeedFiltersInfo): Promise<Page<FeedItemInfo>> {
  if (!hasBackend) return previewHooks().feed.feedPagePreview(request, filters);
  return call("feed_page", { request, filters });
}

/** AJ-E3706: the user's click on a pull request's "Check its state":
 * looked up through their own `gh`, only now. The preview says it can't
 * (no `gh` here); its link still opens. */
export async function feedPrLookUp(url: string): Promise<FeedPrInfo> {
  if (!hasBackend) throw new Error("Looking it up needs GitHub's own command line, gh; the link still opens");
  return call("feed_pr_look_up", { url });
}
