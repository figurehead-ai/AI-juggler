/**
 * H44 (AJ-E3605's finding): at 1024 px a pool's List view beside its
 * inspector is ~500 px wide, and its member rows cut each name to a letter
 * or nothing ("Pl…", "F", " · Asks you"): the tool's name, the time's fixed
 * column and the role menu took the row. The row now measures itself (a
 * container query): short of room the tool is its mark alone (named on
 * hover and to screen readers) and the gaps and time close up. jsdom draws
 * no layout, so the widths themselves are held in a real browser by
 * pool-canvas-gallery's "the List view's member names get real room"
 * (1024 and 1280, both themes); this holds the parts that make it so.
 */
import { cleanup, render, screen, within } from "@testing-library/react";
import { afterEach, expect, it } from "vitest";
import { PoolCardRows } from "./PoolCards";
import type { PagedList } from "../lib/paged";
import type { ContextCard, PoolMemberRow } from "../lib/ipc/pools";
import { instance } from "../test/fixtures";

afterEach(cleanup);

const LONG = "Spike: payment sandbox for the new checkout";
const session = instance({ id: "s-spike", project_id: "storefront" });
const card: ContextCard = { session_id: session.id, name: LONG, place: "storefront · Work Max", tool: "Claude Code", account: "Work Max", state: "running", role: "member", task: { value: null, unavailable: null }, said: { value: null, unavailable: null }, last_activity_ms: null, files: [], files_unavailable: null };
const list: PagedList<PoolMemberRow> = { items: [{ session, card, via: "session", held_by: null }], total: 1, loading: false, stale: false, loadingMore: false, hasMore: false, error: null, loadMore: () => {}, refresh: () => {} };

it("a narrow row keeps its name's room: cut with an ellipsis, whole on hover and in its text; the tool by its mark, named on hover and to screen readers", () => {
  render(<PoolCardRows list={list} sessions={[session]} names={new Map([[session.id, LONG]])} now={0} />);
  const name = screen.getByTestId("pool-card-name");
  expect(name.textContent).toBe(LONG);
  expect(name.getAttribute("title")).toBe(LONG);
  expect(name.className.split(" ")).toContain("truncate");
  // The row is its own container: its narrow form follows its own width
  // (beside the inspector or not), never the window's.
  expect(screen.getByTestId("pool-card").className.split(" ")).toContain("@container/card");
  const tool = screen.getByTestId("pool-card-tool");
  expect(tool.getAttribute("title")).toBe("Claude Code");
  expect(within(tool).getByText("Claude Code").className.split(" ")).toEqual(expect.arrayContaining(["sr-only", "@min-[40rem]/card:not-sr-only"]));
  // Its state stays whole beside the name, outside the part that gives way.
  expect(name.contains(screen.getByTestId("pool-card-state"))).toBe(false);
});
