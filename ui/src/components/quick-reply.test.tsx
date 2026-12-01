/**
 * AJ-E3405 vitest — the quick-reply sheet: a session waiting on you with
 * no open ask (a Needs you item's primary, a notification's click) opens
 * a sheet by its id holding the session page's reply area (AJ-E3403's
 * composer, or AJ-E3404's choice); an open ask keeps its AskCard, so the
 * sheet is for free replies only; Esc and Close give the keyboard back;
 * a sent message closes it; nothing new on the bell.
 */
import { act, cleanup, fireEvent, render, screen, waitFor } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";
import * as reply from "../lib/ipc/reply";
import * as runtime from "../lib/ipc/runtime";
import { NO_ROUTE, type ReplyCapsInfo } from "../lib/ipc/reply";
import { routeOpen, type OpenRoutes } from "../lib/outside";
import { notificationReply, openQuickReply, quickReplyOf, wantsQuickReply } from "../lib/quick-reply";
import { sessionItem } from "../lib/rail-items";
import { instance } from "../test/fixtures";
import type { AskInfo } from "../lib/ipc/runtime";
import type { QuestionPartInfo } from "../types/generated/QuestionPartInfo";
import { QuickReplyHost } from "./QuickReplyHost";
import { QuickReplySheet } from "./QuickReplySheet";

afterEach(() => {
  act(() => openQuickReply(null));
  cleanup();
  vi.restoreAllMocks();
});

const waiting = instance({ id: "w", status: "waiting_user", needs_attention: "waiting_user", label: "Migrate the billing webhooks" });
const part = (n: number): QuestionPartInfo => ({ id: `p${n}`, header: "Branch", question: "Which branch?", choices: [], multi: false, free_text: true, secret: false });
const ask = (session: string, parts = 1): AskInfo => ({ id: "a1", session_id: session, kind: "question", approval_kind: null, summary: "Which branch?", reason: null, options: [], parts: Array.from({ length: parts }, (_, n) => part(n)), asked_at_ms: 0 });

const driven: ReplyCapsInfo = { ...NO_ROUTE, route: "driven", files: false, voice: "Sends as your message" };

describe("AJ-E3405 which items take a quick reply", () => {
  it("a session waiting on you with no open ask the AskCard answers", () => {
    const item = sessionItem(waiting, () => null, false);
    expect(item.need).toBe("asks");
    expect(wantsQuickReply(item, [])).toBe(true);
    // An open ask keeps its AskCard, answered in place.
    expect(wantsQuickReply(item, [ask("w")])).toBe(false);
    expect(wantsQuickReply(item, [ask("other")])).toBe(true);
    // A failure or a limit isn't a reply: its own primary stays.
    expect(wantsQuickReply(sessionItem(instance({ id: "f", status: "failed" }), () => null, false), [])).toBe(false);
    expect(quickReplyOf(item, "Which branch?")).toEqual({ kind: "session", id: "w", title: item.title, asks: "Which branch?" });
  });

  it("a notification's click on a waiting session asks for the sheet, else its page", async () => {
    const asks = vi.spyOn(runtime, "runtimeAsks").mockResolvedValue([]);
    await expect(notificationReply("w", [waiting])).resolves.toMatchObject({ kind: "session", id: "w" });
    asks.mockResolvedValue([ask("w")]);
    await expect(notificationReply("w", [waiting])).resolves.toBeNull();
    // A free question (no choices, no parts) is a free reply.
    asks.mockResolvedValue([ask("w", 0)]);
    await expect(notificationReply("w", [waiting])).resolves.toMatchObject({ id: "w" });
    await expect(notificationReply("gone", [waiting])).resolves.toBeNull();
  });

  it("routes only a notification's own click (page `reply`) to it; the Floor's doors open the page", () => {
    const none = () => undefined;
    const to: OpenRoutes = { remote: none, session: vi.fn(), reply: vi.fn(), centre: none, home: none, page: none, app: none, account: none, tasks: none, conversation: none, pool: none, settings: none };
    routeOpen({ session_id: "w", page: "reply" }, to);
    expect(to.reply).toHaveBeenCalledWith("w");
    routeOpen({ session_id: "w", page: null }, to);
    expect(to.session).toHaveBeenCalledWith("w");
  });
});

describe("AJ-E3405 the sheet", () => {
  it("holds the page's composer for a session it can send to, focused; a sent message closes it", async () => {
    vi.spyOn(reply, "replyCaps").mockResolvedValue(driven);
    const send = vi.spyOn(reply, "replySend").mockResolvedValue({ session_id: "w", how: "sent" });
    const opener = document.createElement("button");
    document.body.append(opener);
    opener.focus();
    act(() => openQuickReply({ kind: "session", id: "w", title: "Migrate the billing webhooks", asks: "Which branch?" }));
    render(<QuickReplyHost sessions={[waiting]} onOpenSession={vi.fn()} />);
    const sheet = await screen.findByTestId("quick-reply");
    expect(sheet.dataset.session).toBe("w");
    expect(screen.getByRole("dialog", { name: "Migrate the billing webhooks" })).toBe(sheet);
    expect(screen.getByTestId("quick-reply-asks").textContent).toBe("It asks: “Which branch?”");
    const box = await screen.findByTestId<HTMLTextAreaElement>("composer-input");
    await waitFor(() => expect(document.activeElement).toBe(box));
    fireEvent.change(box, { target: { value: "main" } });
    // Return makes a line; only ⌘↩ (or Send) sends.
    fireEvent.keyDown(box, { key: "Enter" });
    expect(send).not.toHaveBeenCalled();
    fireEvent.keyDown(box, { key: "Enter", metaKey: true });
    await waitFor(() => expect(send).toHaveBeenCalledWith("w", "main", []));
    await waitFor(() => expect(screen.queryByTestId("quick-reply")).toBeNull());
    opener.remove();
  });

  it("holds AJ-E3404's choice for a session it can't send to; Open its page and Esc", async () => {
    vi.spyOn(reply, "replyCaps").mockResolvedValue(NO_ROUTE);
    const desktop = instance({ id: "d", kind: "desktop", status: "waiting_user", needs_attention: "waiting_user" });
    const onOpenSession = vi.fn();
    act(() => openQuickReply({ kind: "session", id: "d", title: "Review the plan", asks: null }));
    render(<QuickReplyHost sessions={[desktop]} onOpenSession={onOpenSession} />);
    expect((await screen.findByTestId("reply-held")).dataset.held).toBe("desktop");
    expect(screen.queryByTestId("composer-input")).toBeNull();
    fireEvent.click(screen.getByTestId("quick-reply-open"));
    expect(onOpenSession).toHaveBeenCalledWith("d");
    await waitFor(() => expect(screen.queryByTestId("quick-reply")).toBeNull());
    act(() => openQuickReply({ kind: "session", id: "d", title: "Review the plan", asks: null }));
    await screen.findByTestId("quick-reply");
    fireEvent.keyDown(document, { key: "Escape" });
    await waitFor(() => expect(screen.queryByTestId("quick-reply")).toBeNull());
  });

  it("closes itself when its session is gone from the lists", async () => {
    render(<QuickReplySheet target={{ kind: "session", id: "gone", title: "x", asks: null }} sessions={[]} onOpenSession={vi.fn()} />);
    expect(screen.queryByTestId("quick-reply")).toBeNull();
  });
});
