/**
 * 0.5.8 walk finding: the walk read the rail's Pin as changing only its
 * tooltip ("Unpin") while `aria-pressed` and its colour stayed unpinned.
 * At 979df109b the three agree in the preview, on a session's row and a
 * conversation's (checked by hand too), and `aria-label` staying "Pin …"
 * is the toggle-button pattern (`aria-pressed` carries the state). One
 * cause it could have had was real: the preview's stand-ins change their
 * session rows in place, and the list answered those same rows, so a new
 * list compared equal to the one shown (`keepIfSame`) and a change could be
 * hidden. The preview now answers with copies, as the backend does, and the
 * Pin's three reads are held together by this test.
 */
import { act, cleanup, render, waitFor } from "@testing-library/react";
import { afterEach, beforeEach, expect, it, vi } from "vitest";
import { instancesList } from "./lib/ipc/instances";
import { sessionSetPinned } from "./lib/ipc/manage";

vi.mock("./components/TerminalView", () => ({
  TerminalView: ({ id }: { id: string }) => <div data-testid={`terminal-${id}`} />,
}));

beforeEach(() => {
  window.matchMedia ??= ((query: string) =>
    ({ matches: false, media: query, onchange: null, addListener() {}, removeListener() {}, addEventListener() {}, removeEventListener() {}, dispatchEvent: () => false }) as MediaQueryList);
  localStorage.setItem("aij.onboarding.dismissed", "1");
  sessionStorage.setItem("aij.ready.skipped", "1");
});
afterEach(() => {
  cleanup();
  localStorage.clear();
  sessionStorage.clear();
});

/** Each pin button's three reads of its pin: they must agree. */
const reads = (button: HTMLElement) => ({
  pressed: button.getAttribute("aria-pressed") === "true",
  tooltip: button.getAttribute("title") === "Unpin",
  colour: button.className.includes("text-accent-hi"),
});

it("the preview answers with copies: a session changed after a read is a new row in the next list", async () => {
  const before = await instancesList();
  const row = before.find((session) => session.pinned !== true)!;
  await sessionSetPinned(row.id, true);
  expect(row.pinned).not.toBe(true);
  const after = await instancesList();
  expect(after.find((session) => session.id === row.id)?.pinned).toBe(true);
  await sessionSetPinned(row.id, false);
});

it("a click on a session row's Pin turns its tooltip, aria-pressed and colour together, and back", async () => {
  const { default: App } = await import("./App");
  const view = render(<App />);
  // A session's row (its menu is "Session actions for …"): its pin is the
  // session's own record, read back from the list.
  const first = await waitFor(() => {
    const found = view.getAllByTestId("row-pin").find((button) => button.parentElement?.querySelector('[aria-label^="Session actions for"]'));
    expect(found).toBeDefined();
    return found!;
  });
  const name = first.getAttribute("aria-label")!;
  const buttons = () => view.getAllByTestId("row-pin").filter((button) => button.getAttribute("aria-label") === name);
  const was = reads(first).pressed;
  const all = (pinned: boolean) => ({ pressed: pinned, tooltip: pinned, colour: pinned });
  expect(reads(first)).toEqual(all(was));

  act(() => first.click());
  await waitFor(() => {
    for (const button of buttons()) expect(reads(button)).toEqual(all(!was));
  });

  act(() => buttons()[0]!.click());
  await waitFor(() => {
    for (const button of buttons()) expect(reads(button)).toEqual(all(was));
  });
});
