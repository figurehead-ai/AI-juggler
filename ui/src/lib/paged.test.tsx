import { afterEach, describe, expect, it, vi } from "vitest";
import { act, cleanup, fireEvent, render, screen, waitFor } from "@testing-library/react";
import { forgetPaged, KEEP_PAGES, pageOf, prefetchPaged, refreshPaged, rememberedPage, usePagedList, type FetchPage, type PagedList as Paged } from "./paged";
import { PagedList } from "../components/PagedList";
import { errorText } from "./bridge";

afterEach(() => {
  cleanup();
  forgetPaged();
});

type Row = { id: string; title: string };
const rows = (n: number, prefix = "r"): Row[] => Array.from({ length: n }, (_, i) => ({ id: `${prefix}${i}`, title: `Session ${i}` }));

/** A backend whose answers wait until the test releases them. */
function backend(all: () => Row[]) {
  const asked: { cursor: string | null; limit: number | null }[] = [];
  const pending: (() => void)[] = [];
  const fetchPage: FetchPage<Row> = (request) => {
    asked.push({ cursor: request.cursor, limit: request.limit });
    return new Promise((resolve) => pending.push(() => resolve(pageOf(all(), request))));
  };
  const release = async () => {
    await act(async () => {
      while (pending.length) pending.shift()!();
      await Promise.resolve();
    });
  };
  return { asked, fetchPage, release };
}

function Probe({ listKey, fetchPage, pageSize, shared, maxPages, out }: { listKey: string | null; fetchPage: FetchPage<Row>; pageSize?: number; shared?: boolean; maxPages?: number; out: { list?: Paged<Row> } }) {
  out.list = usePagedList(listKey, fetchPage, { pageSize, keyOf: (row) => row.id, shared, maxPages });
  return null;
}

describe("pageOf (the backend's page shape)", () => {
  it("cuts pages at their boundaries and says when the last one is reached", () => {
    const all = rows(5);
    const first = pageOf(all, { cursor: null, limit: 2 });
    expect(first.items.map((r) => r.id)).toEqual(["r0", "r1"]);
    const second = pageOf(all, { cursor: first.next_cursor, limit: 2 });
    expect(second.items.map((r) => r.id)).toEqual(["r2", "r3"]);
    const last = pageOf(all, { cursor: second.next_cursor, limit: 2 });
    expect(last.items.map((r) => r.id)).toEqual(["r4"]);
    expect(last.next_cursor).toBeNull();
    expect(pageOf(all, { cursor: null, limit: 5000 }).items).toHaveLength(5);
    expect(pageOf([], { cursor: null, limit: null })).toEqual({ items: [], next_cursor: null, total: 0 });
  });
});

describe("usePagedList", () => {
  it("reads the first page, then the next on loadMore, without doubling a row", async () => {
    const all = rows(120);
    const api = backend(() => all);
    const out: { list?: Paged<Row> } = {};
    render(<Probe listKey="history" fetchPage={api.fetchPage} pageSize={50} out={out} />);
    expect(out.list!.loading).toBe(true);
    await api.release();
    expect(out.list!.items).toHaveLength(50);
    expect(out.list!.hasMore).toBe(true);
    expect(out.list!.total).toBe(120);
    act(() => out.list!.loadMore());
    act(() => out.list!.loadMore()); // a second ask while one is in flight is ignored
    expect(api.asked).toHaveLength(2);
    expect(out.list!.loadingMore).toBe(true);
    await api.release();
    expect(out.list!.items.map((r) => r.id).slice(48, 52)).toEqual(["r48", "r49", "r50", "r51"]);
    expect(new Set(out.list!.items.map((r) => r.id)).size).toBe(100);
  });

  it("shows a list opened again at once from memory, and reads it again behind it", async () => {
    let all = rows(3);
    const api = backend(() => all);
    const out: { list?: Paged<Row> } = {};
    const first = render(<Probe listKey="sessions:p1" fetchPage={api.fetchPage} out={out} />);
    await api.release();
    first.unmount();
    all = [{ id: "new", title: "New" }, ...all];
    render(<Probe listKey="sessions:p1" fetchPage={api.fetchPage} out={out} />);
    // The very first render has the remembered rows: no skeleton.
    expect(out.list!.loading).toBe(false);
    expect(out.list!.stale).toBe(true);
    expect(out.list!.items.map((r) => r.id)).toEqual(["r0", "r1", "r2"]);
    await api.release();
    expect(out.list!.stale).toBe(false);
    expect(out.list!.items[0]!.id).toBe("new");
  });

  it("a read past its deadline says so in words, its key for the log alone", async () => {
    vi.useFakeTimers();
    const warned = vi.spyOn(console, "warn").mockImplementation(() => undefined);
    try {
      const out: { list?: Paged<Row> } = {};
      const key = 'subagents:p:proj-1:{"view":"all"}';
      render(<Probe listKey={key} fetchPage={() => new Promise(() => undefined)} out={out} />);
      await act(async () => vi.advanceTimersByTimeAsync(12_000));
      expect(errorText(out.list!.error)).toBe("the list took longer than 12 s");
      expect(String(warned.mock.calls[0]?.[0])).toContain(key);
    } finally {
      warned.mockRestore();
      vi.useRealTimers();
    }
  });

  it("drops an answer for a key it has moved on from", async () => {
    const api = backend(() => rows(3, "a"));
    const other = backend(() => rows(2, "b"));
    const out: { list?: Paged<Row> } = {};
    const view = render(<Probe listKey="a" fetchPage={api.fetchPage} out={out} />);
    view.rerender(<Probe listKey="b" fetchPage={other.fetchPage} out={out} />);
    await other.release();
    await api.release();
    expect(out.list!.items.map((r) => r.id)).toEqual(["b0", "b1"]);
  });

  it("is read again when refreshPaged names it, and prefetch fills memory for the first open", async () => {
    let all = rows(2);
    const api = backend(() => all);
    const out: { list?: Paged<Row> } = {};
    render(<Probe listKey="history:ended" fetchPage={api.fetchPage} out={out} />);
    await api.release();
    all = rows(4);
    act(() => refreshPaged("history:"));
    await api.release();
    expect(out.list!.items).toHaveLength(4);

    const fetchPage = vi.fn(async (request: { cursor: string | null; limit: number | null }) => pageOf(rows(80), request));
    await prefetchPaged("usage:rows", fetchPage, 30);
    await prefetchPaged("usage:rows", fetchPage, 30);
    expect(fetchPage).toHaveBeenCalledTimes(1);
    expect(rememberedPage<Row>("usage:rows")!.items).toHaveLength(30);
  });

  // NY1 (0.4.6 rc3a): Home, opened, read a need back while the rail and
  // the bell, read before under the same key, never showed it.
  it("a shared list shows what another under its key read, the newest read winning; one not shared keeps its own", async () => {
    let all = rows(1, "old");
    const answers: (() => void)[] = [];
    const fetchPage: FetchPage<Row> = (request) => {
      const page = pageOf(all, request);
      return new Promise((resolve) => answers.push(() => resolve(page)));
    };
    const rail: { list?: Paged<Row> } = {};
    const own: { list?: Paged<Row> } = {};
    const view = render(
      <>
        <Probe listKey="notices:needs" fetchPage={fetchPage} shared out={rail} />
        <Probe listKey="notices:needs" fetchPage={fetchPage} out={own} />
      </>,
    );
    await act(async () => answers.splice(0).forEach((answer) => answer()));
    expect(rail.list!.items.map((r) => r.id)).toEqual(["old0"]);
    // The rail reads again (an older read), then Home opens (a newer one);
    // the newer answers first.
    act(() => rail.list!.refresh());
    all = rows(2, "new");
    const home: { list?: Paged<Row> } = {};
    view.rerender(
      <>
        <Probe listKey="notices:needs" fetchPage={fetchPage} shared out={rail} />
        <Probe listKey="notices:needs" fetchPage={fetchPage} out={own} />
        <Probe listKey="notices:needs" fetchPage={fetchPage} shared out={home} />
      </>,
    );
    const [older, newer] = answers.splice(0);
    await act(async () => newer!());
    await act(async () => older!());
    expect(home.list!.items.map((r) => r.id)).toEqual(["new0", "new1"]);
    expect(rail.list!.items.map((r) => r.id)).toEqual(["new0", "new1"]);
    expect(own.list!.items.map((r) => r.id)).toEqual(["old0"]);
  });

  // AJ-E805 R3 (idle CPU): each change read Needs you's list once for each
  // place showing it (four a change on the 0.5.3 probe).
  it("a change reads a shared list once, however many places show it, and every one shows that read", async () => {
    let all = rows(1, "old");
    const { asked, fetchPage, release } = backend(() => all);
    const places = [{}, {}, {}] as { list?: Paged<Row> }[];
    const own: { list?: Paged<Row> } = {};
    render(
      <>
        {places.map((out, at) => <Probe key={at} listKey="notices:needs" fetchPage={fetchPage} shared out={out} />)}
        <Probe listKey="notices:needs" fetchPage={fetchPage} out={own} />
      </>,
    );
    await release();
    const first = asked.length;
    all = rows(2, "new");
    act(() => refreshPaged("notices:"));
    // One read for the three shared places, one for the list of its own.
    expect(asked.length - first).toBe(2);
    await release();
    for (const out of places) expect(out.list!.items.map((r) => r.id)).toEqual(["new0", "new1"]);
    expect(own.list!.items.map((r) => r.id)).toEqual(["new0", "new1"]);
  });
});

// 0.5.5 J20: a windowed list keeps at most KEEP_PAGES pages; the far ones
// are let go and read again by cursor; a refresh never shrinks it.
describe("useWindowedPages (J20)", () => {
  const Windowed = ({ fetchPage, out }: { fetchPage: FetchPage<Row>; out: { list?: Paged<Row> } }) => <Probe listKey="windowed" fetchPage={fetchPage} pageSize={20} maxPages={KEEP_PAGES} out={out} />;

  it("keeps at most KEEP_PAGES pages, letting go of the ones above, and reads them again by cursor", async () => {
    const all = rows(1_000);
    const api = backend(() => all);
    const out: { list?: Paged<Row> } = {};
    render(<Windowed fetchPage={api.fetchPage} out={out} />);
    await api.release();
    for (let page = 1; page < KEEP_PAGES + 5; page += 1) {
      act(() => out.list!.loadMore());
      await api.release();
    }
    const list = out.list!;
    expect(list.pagesKept).toBe(KEEP_PAGES);
    expect(list.items).toHaveLength(KEEP_PAGES * 20);
    expect(list.skipped).toBe(5 * 20);
    expect(list.items[0]!.id).toBe("r100");
    // Back up: the page let go just above is read again by its cursor,
    // and the furthest one below is let go instead.
    act(() => out.list!.loadBefore!());
    await api.release();
    expect(out.list!.items[0]!.id).toBe("r80");
    expect(out.list!.skipped).toBe(80);
    expect(out.list!.skippedAfter).toBe(20);
    expect(out.list!.items).toHaveLength(KEEP_PAGES * 20);
    expect(api.asked[api.asked.length - 1]).toEqual({ cursor: "80", limit: 20 });
    // Down again: the page let go below comes back from the last kept page.
    act(() => out.list!.loadMore());
    await api.release();
    expect(out.list!.items[out.list!.items.length - 1]!.id).toBe("r299");
    expect(out.list!.skippedAfter).toBe(0);
  });

  it("a page read again meets the rows kept even when rows were put in above meanwhile", async () => {
    let all = rows(400);
    // The backend's cursors are keyset ones: the last row's key.
    const keyset: FetchPage<Row> = async (request) => {
      const start = request.cursor === null ? 0 : all.findIndex((row) => row.id === request.cursor) + 1;
      const items = all.slice(start, start + (request.limit ?? 50));
      const last = items[items.length - 1];
      return { items, next_cursor: last && start + items.length < all.length ? last.id : null, total: all.length };
    };
    const api = { ...backend(() => all), fetchPage: keyset };
    const out: { list?: Paged<Row> } = {};
    render(<Windowed fetchPage={api.fetchPage} out={out} />);
    await api.release();
    for (let page = 1; page < KEEP_PAGES + 1; page += 1) {
      act(() => out.list!.loadMore());
      await api.release();
    }
    expect(out.list!.items[0]!.id).toBe("r20");
    // Three rows put in at r10: the page let go (r0–r19) now ends at r16.
    all = [...all.slice(0, 10), ...rows(3, "x"), ...all.slice(10)];
    act(() => out.list!.loadBefore!());
    await api.release();
    await api.release();
    const ids = out.list!.items.map((row) => row.id);
    expect(ids.slice(0, 3)).toEqual(["r0", "r1", "r2"]);
    expect(ids).toContain("r19");
    expect(new Set(ids).size).toBe(ids.length);
  });

  it("a refresh reads again the rows shown (past 200), from the first kept page, and never snaps back", async () => {
    let all = rows(600);
    const api = backend(() => all);
    const out: { list?: Paged<Row> } = {};
    render(<Probe listKey="long" fetchPage={api.fetchPage} pageSize={100} out={out} />);
    await api.release();
    for (let page = 1; page < 4; page += 1) {
      act(() => out.list!.loadMore());
      await api.release();
    }
    expect(out.list!.items).toHaveLength(400);
    all = [{ id: "new", title: "New" }, ...all];
    act(() => refreshPaged("long"));
    await api.release();
    await api.release();
    // Before J20 it read 200 again and the list shrank to 200.
    expect(out.list!.items.length).toBeGreaterThanOrEqual(400);
    expect(out.list!.items[0]!.id).toBe("new");
  });
});

describe("PagedList", () => {
  function List({ fetchPage, listKey = "list" }: { fetchPage: FetchPage<Row>; listKey?: string }) {
    const list = usePagedList(listKey, fetchPage, { keyOf: (row) => row.id });
    return (
      <PagedList
        list={list}
        keyOf={(row) => row.id}
        label="Sessions"
        empty={<p>No sessions</p>}
        rowHeight={40}
        renderRow={(row) => (
          <button type="button" data-testid="row">
            {row.title}
          </button>
        )}
      />
    );
  }

  it("shows its skeleton in the very first render", () => {
    const api = backend(() => rows(10));
    render(<List fetchPage={api.fetchPage} />);
    expect(screen.getByTestId("paged-list-skeleton").getAttribute("aria-busy")).toBe("true");
  });

  it("draws only the rows in view of a long list, and says how many there are", async () => {
    const all = rows(200);
    const api = backend(() => all);
    render(<List fetchPage={(request) => api.fetchPage({ ...request, limit: 200 })} />);
    await api.release();
    const drawn = screen.getAllByTestId("row");
    // jsdom's view is 768 px: 20 rows of 40 px, one view of overscan
    // below and 6 rows more (J20), not 200.
    expect(drawn.length).toBeGreaterThan(10);
    expect(drawn.length).toBeLessThan(60);
    const first = screen.getAllByRole("listitem")[0]!;
    expect(first.getAttribute("aria-setsize")).toBe("200");
    expect(first.getAttribute("aria-posinset")).toBe("1");
  });

  it("reads the next page from its Load more button, and moves by arrow key", async () => {
    const all = rows(60);
    const api = backend(() => all);
    render(<List fetchPage={(request) => api.fetchPage({ ...request, limit: 25 })} />);
    await api.release();
    // The end is near in a 768 px view: the next page is asked at once.
    await api.release();
    await waitFor(() => expect(api.asked.length).toBeGreaterThanOrEqual(2));
    await api.release();
    const more = screen.queryByTestId("paged-list-more");
    if (more) {
      fireEvent.click(more);
      await api.release();
    }
    expect(screen.queryByTestId("paged-list-more")).toBeNull();
    const buttons = screen.getAllByTestId("row");
    buttons[0]!.focus();
    fireEvent.keyDown(buttons[0]!, { key: "ArrowDown" });
    await waitFor(() => expect(document.activeElement?.textContent).toBe("Session 1"));
  });

  it("says when there's nothing, and never shows a skeleton for an empty answer", async () => {
    const api = backend(() => []);
    render(<List fetchPage={api.fetchPage} />);
    await api.release();
    expect(screen.getByText("No sessions")).toBeTruthy();
    expect(screen.queryByTestId("paged-list-skeleton")).toBeNull();
  });
});
