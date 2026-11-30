/**
 * AJ-E3614 (D-117, sheets, dialogs and toasts, calm): a toast is neutral
 * unless something broke; a note's banner never spends the view's one
 * filled button; the switch's summary panel and its marks carry no tint;
 * a running step holds still; a fact about a setting or a process is a
 * note, never amber. The browser measures the rest
 * (tests/visual/attention-budget.spec.ts, (xix)).
 */
import { act, cleanup, render, screen, within } from "@testing-library/react";
import { afterEach, describe, expect, it } from "vitest";
import { resetToasts, showToast, ToastHost } from "./Toast";
import { Banner } from "./Banner";
import { Fact, FactPanel } from "./switch/Facts";
import { CARRY_TONES } from "./switch/carry-marks";
import { DoneHead, StepList } from "./switch/StepParts";
import { NoticeMark } from "./NoticeRow";
import { toneOf } from "../lib/notice-words";
import { IconInfo } from "./icons-actions";

afterEach(() => {
  cleanup();
  resetToasts();
});

describe("toasts, calm", () => {
  it("draws a result's mark as its glyph alone, never a tinted circle, and keeps the time bar off the accent", () => {
    render(<ToastHost />);
    act(() => void showToast({ id: "a", message: "Parked until its reset.", undo: { onUndo: () => {} } }));
    act(() => void showToast({ id: "b", message: "Saved.", tone: "success" }));
    act(() => void showToast({ id: "c", message: "Couldn't continue it here", tone: "warning" }));
    const marks = screen.getAllByTestId("toast-mark");
    expect(marks.map((mark) => mark.className.match(/text-(muted|success|warning)/)?.[1])).toEqual(["muted", "success", "warning"]);
    for (const mark of marks) expect(mark.className).not.toMatch(/\bbg-|rounded-full/);
    for (const toast of screen.getAllByTestId("toast")) {
      expect(toast.className).toContain("border-hairline");
      expect(toast.className).not.toMatch(/border-(danger|warning)/);
    }
    expect(screen.getAllByTestId("toast").map((toast) => toast.dataset.level)).toEqual(["0", "0", "2"]);
    expect(screen.getAllByTestId("toast-time")[0]!.className).not.toContain("accent");
  });

  it("makes a failure the one loud toast: L3, a red ✕ on the broken Alert's tint, no red outline", () => {
    render(<ToastHost />);
    act(() => void showToast({ message: "Couldn't delete the pool", detail: "It is in use.", tone: "error" }));
    const toast = screen.getByTestId("toast");
    expect(toast.dataset.level).toBe("3");
    expect(toast.className).toContain("color-mix");
    expect(toast.className).not.toContain("border-danger");
    const mark = within(toast).getByTestId("toast-mark");
    expect(mark.textContent).toBe("✕");
    expect(mark.className).toContain("text-danger");
  });
});

describe("banners at their level", () => {
  it("gives a note's main action the filled secondary, and keeps the primary on a banner that needs you", () => {
    render(
      <>
        <Banner tone="accent" title="AI Juggler 0.2.0 is available" actions={[{ label: "Review", primary: true, onClick: () => {} }, { label: "Not now", quiet: true, onClick: () => {} }]} />
        <Banner tone="warning" title="Work Max needs its sign-in" actions={[{ label: "Sign in", primary: true, onClick: () => {} }]} />
      </>,
    );
    expect(screen.getByRole("button", { name: "Review" }).hasAttribute("data-primary")).toBe(false);
    expect(screen.getByRole("button", { name: "Review" }).className).toContain("bg-control");
    expect(screen.getByRole("button", { name: "Not now" }).className).not.toContain("bg-control");
    expect(screen.getByRole("button", { name: "Sign in" }).hasAttribute("data-primary")).toBe(true);
  });
});

describe("the switch's panels and marks", () => {
  it("draws the summary panel on the inset tone, no accent, no rules; a plain fact's icon muted", () => {
    render(
      <FactPanel testId="panel">
        <Fact icon={IconInfo} label="Copies" testId="plain">
          The conversation
        </Fact>
        <Fact icon={IconInfo} label="Carries" tone="done" testId="done">
          All of it
        </Fact>
      </FactPanel>,
    );
    const panel = screen.getByTestId("panel");
    expect(panel.className).toContain("bg-surface-2");
    expect(panel.className).not.toMatch(/accent|divide-/);
    expect(screen.getByTestId("plain").querySelector("svg")!.getAttribute("class")).toContain("text-muted");
    expect(screen.getByTestId("done").querySelector("svg")!.getAttribute("class")).toContain("text-success");
  });

  it("puts every carried thing on one neutral tile, its hue on the icon (never an amber fill)", () => {
    for (const tone of Object.values(CARRY_TONES)) expect(tone.chip).toBe("bg-surface-3");
    expect(CARRY_TONES.missing.icon).toBe("text-muted");
  });

  it("holds the running step still (no spinner) and the done tick off a green tile", () => {
    render(
      <>
        <StepList steps={["Quit both apps", "Move the conversation", "Reopen both"]} at={1} testId="step" />
        <DoneHead title="On Personal now" help="Send a message to check it answers there." />
      </>,
    );
    expect(document.querySelector(".animate-spin")).toBeNull();
    expect(screen.getByTestId("step-now-mark").className).toContain("dot-live");
    expect(document.querySelector(".bg-success-soft")).toBeNull();
  });
});

describe("the notification centre's marks", () => {
  it("draws every notice's mark on the neutral tile, its level's hue on the icon; leftovers and a paused Keep alive are notes", () => {
    for (const kind of ["asks", "quota", "leftovers", "finished", "failed", "update"]) render(<NoticeMark notice={{ kind }} />);
    const marks = screen.getAllByTestId("notice-mark");
    for (const mark of marks) {
      // H38: the control step, one off whatever it sits on (the centre is surface-2).
      expect(mark.className).toContain("bg-control");
      expect(mark.className).not.toMatch(/-soft\b/);
    }
    expect(marks.map((mark) => mark.className.match(/text-(warning|muted|success|danger)/)?.[1])).toEqual(["warning", "warning", "muted", "success", "danger", "muted"]);
    expect(toneOf("keep-alive-paused")).toBe("note");
    expect(toneOf("app-not-started")).toBe("note");
    expect(toneOf("stuck")).toBe("warn");
  });
});
