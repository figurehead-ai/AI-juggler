/**
 * AJ-E3403 vitest — the composer: several lines (Return a new line, ⌘↩
 * sends), pictures as chips checked before they go, `/` and `@` lists
 * (suggested, then all; ↑ ↓ Return pick; Esc closes), steering words
 * while it works, Send waiting while a question is open, nothing sent
 * but by the user's Send; a session AI Juggler can't answer has no box.
 */
import { act, cleanup, fireEvent, render, screen, waitFor } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";
import * as reply from "../../lib/ipc/reply";
import type { ReplyCapsInfo } from "../../lib/ipc/reply";
import { Composer, pictureRefusal } from "./Composer";
import { ReplyArea } from "./ReplyArea";
import { pickInto, triggerAt } from "./composer-picker";

afterEach(() => {
  cleanup();
  vi.restoreAllMocks();
  localStorage.clear();
});

const caps = (over: Partial<ReplyCapsInfo> = {}): ReplyCapsInfo => ({
  route: "driven",
  waiting: null,
  images: { max_bytes: 5_000_000, max_count: 2, media_types: ["image/png", "image/jpeg", "image/gif", "image/webp"] },
  images_why: null,
  steer: false,
  commands: [
    { name: "review", description: "Review the diff", source: "project" },
    { name: "release", description: null, source: "skill" },
  ],
  files: true,
  voice: "Sends as your message",
  ...over,
});

function sends() {
  return vi.spyOn(reply, "replySend").mockResolvedValue({ session_id: "s1", how: "sent" });
}

const type = (value: string) => {
  const box = screen.getByTestId<HTMLTextAreaElement>("composer-input");
  fireEvent.change(box, { target: { value, selectionStart: value.length } });
  box.setSelectionRange(value.length, value.length);
  return box;
};

describe("AJ-E3403 the composer", () => {
  it("keeps several lines and sends only on ⌘↩ or Send", async () => {
    const send = sends();
    render(<Composer sessionId="s1" caps={caps()} speaker="Claude" />);
    const box = type("first line\nsecond line");
    expect(screen.getByPlaceholderText("Message Claude…")).toBe(box);
    fireEvent.keyDown(box, { key: "Enter" });
    expect(send).not.toHaveBeenCalled();
    fireEvent.keyDown(box, { key: "Enter", metaKey: true });
    await waitFor(() => expect(send).toHaveBeenCalledWith("s1", "first line\nsecond line", []));
    await waitFor(() => expect(box.value).toBe(""));
    expect(screen.getByTestId("composer-voice").textContent).toBe("Sends as your message");
  });

  it("says it adds to the running turn while it works, and waits while it asks", () => {
    const send = sends();
    const { rerender } = render(<Composer sessionId="s1" caps={caps({ steer: true, voice: "Adds to what it's doing" })} speaker="Claude" />);
    expect(screen.getByPlaceholderText("Add to what it's doing…")).toBeTruthy();
    rerender(<Composer sessionId="s1" caps={caps({ waiting: "It's asking something: answer it in its terminal first", route: "terminal" })} speaker="Claude" />);
    type("yes");
    expect(screen.getByTestId("composer-voice").textContent).toBe("It's asking something: answer it in its terminal first");
    expect(screen.getByTestId<HTMLButtonElement>("composer-send").disabled).toBe(true);
    fireEvent.keyDown(screen.getByTestId("composer-input"), { key: "Enter", metaKey: true });
    expect(send).not.toHaveBeenCalled();
  });

  it("takes pasted pictures as chips, checks them, and sends them with the words", async () => {
    const send = sends();
    render(<Composer sessionId="s1" caps={caps()} speaker="Claude" />);
    const box = screen.getByTestId("composer-input");
    const png = new File([new Uint8Array([0x89, 0x50, 0x4e, 0x47])], "shot.png", { type: "image/png" });
    const svg = new File(["<svg/>"], "a.svg", { type: "image/svg+xml" });
    fireEvent.paste(box, { clipboardData: { files: [png, svg] } });
    await waitFor(() => expect(screen.getAllByRole("img")).toHaveLength(1));
    expect(screen.getByTestId("composer-note").textContent).toBe("Pictures are PNG, JPEG, GIF or WebP");
    expect(screen.getByTestId("composer-note").className).not.toContain("danger");
    fireEvent.click(screen.getByTestId("composer-send"));
    await waitFor(() => expect(send).toHaveBeenCalledWith("s1", "", [{ media_type: "image/png", data: "iVBORw==" }]));
  });

  it("greys the picture button with why when the route takes none", () => {
    render(<Composer sessionId="s1" caps={caps({ route: "terminal", images: null, images_why: "Pictures go only to sessions AI Juggler runs without a terminal" })} speaker="Claude" />);
    const add = screen.getByTestId<HTMLButtonElement>("composer-add-picture");
    expect(add.disabled).toBe(true);
    expect(add.title).toBe("Pictures go only to sessions AI Juggler runs without a terminal");
  });

  it("offers the tool's commands after `/`, used ones first, and puts the pick in", async () => {
    localStorage.setItem("aij.composer.used", JSON.stringify(["release"]));
    render(<Composer sessionId="s1" caps={caps()} speaker="Claude" />);
    const box = type("/re");
    const list = screen.getByTestId("composer-picker");
    expect(list.getAttribute("data-kind")).toBe("slash");
    expect(list.textContent).toContain("Suggested");
    expect(screen.getAllByTestId("composer-option").map((option) => option.textContent)).toEqual(["/release", "/reviewReview the diff"]);
    fireEvent.keyDown(box, { key: "ArrowDown" });
    fireEvent.keyDown(box, { key: "Enter" });
    expect(box.value).toBe("/review ");
    expect(screen.queryByTestId("composer-picker")).toBeNull();
  });

  it("offers the project's files after `@`, changed ones first; Esc closes", async () => {
    const files = vi.spyOn(reply, "replyFiles").mockResolvedValue([
      { path: "src/cart.ts", suggested: true },
      { path: "src/cart/total.ts", suggested: false },
    ]);
    render(<Composer sessionId="s1" caps={caps()} speaker="Claude" />);
    const box = type("look at @car");
    await waitFor(() => expect(screen.getAllByTestId("composer-option")).toHaveLength(2));
    expect(files).toHaveBeenCalledWith("s1", "car");
    expect(screen.getByTestId("composer-picker").textContent).toMatch(/Suggested.*src\/cart\.ts.*All.*src\/cart\/total\.ts/u);
    fireEvent.keyDown(box, { key: "Escape" });
    expect(screen.queryByTestId("composer-picker")).toBeNull();
  });

  it("says what failed when a send is refused", async () => {
    vi.spyOn(reply, "replySend").mockRejectedValue(new Error("a turn is running"));
    render(<Composer sessionId="s1" caps={caps()} speaker="Claude" />);
    type("hi");
    fireEvent.click(screen.getByTestId("composer-send"));
    await waitFor(() => expect(screen.getByTestId("composer-note").getAttribute("role")).toBe("alert"));
  });
});

describe("AJ-E3403 the reply area", () => {
  it("is the composer for a session AI Juggler can answer, and nothing for any other", async () => {
    vi.spyOn(reply, "replyCaps").mockImplementation(async (id: string) => (id === "own" ? caps({ route: "terminal" }) : reply.NO_ROUTE));
    const { rerender } = render(<ReplyArea sessionId="own" speaker="Claude" stateKey="idle" />);
    expect((await screen.findByTestId("reply-area")).getAttribute("data-route")).toBe("terminal");
    rerender(<ReplyArea sessionId="desktop" speaker="Claude" stateKey="idle" />);
    await act(async () => {});
    expect(screen.queryByTestId("reply-area")).toBeNull();
  });
});

describe("AJ-E3403 the lists' triggers and the picture checks", () => {
  it("reads `/` only at the box's start and `@` only at a word's start", () => {
    expect(triggerAt("/rev", 4)).toEqual({ kind: "slash", query: "rev", start: 0 });
    expect(triggerAt("run /rev", 8)).toBeNull();
    expect(triggerAt("see @src/ca", 11)).toEqual({ kind: "file", query: "src/ca", start: 4 });
    expect(triggerAt("mail a@b", 8)).toBeNull();
    expect(pickInto("see @ca now", 7, { kind: "file", query: "ca", start: 4 }, "src/cart.ts")).toEqual({ text: "see @src/cart.ts  now", caret: 17 });
  });

  it("refuses what can't go, in words", () => {
    const c = caps();
    expect(pictureRefusal(c, { type: "image/png", size: 10 }, 0)).toBeNull();
    expect(pictureRefusal(c, { type: "image/png", size: 6_000_000 }, 0)).toBe("A picture is at most 5 MB");
    expect(pictureRefusal(c, { type: "image/png", size: 10 }, 2)).toBe("At most 2 pictures at a time");
    expect(pictureRefusal(caps({ images: null, images_why: "No pictures here" }), { type: "image/png", size: 1 }, 0)).toBe("No pictures here");
  });
});
