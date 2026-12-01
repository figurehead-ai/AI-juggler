/**
 * AJ-E3618 (D-126) — the shared kit's pieces for the making screens, each
 * found by its role and name (the way a person and a screen reader meet
 * it): the "What happens" panel and its copied / never-copied lists, the
 * step marks for a flow of two or three steps, a step's heading, the live
 * preview and its folded strip, the one "Recommended" tag, and the
 * `data-kit` marks VALIDATION N6 reads on a rich screen.
 */
import { cleanup, render, screen, within } from "@testing-library/react";
import { afterEach, describe, expect, it } from "vitest";
import { CarryList, Fact, FactPanel } from "./FactPanel";
import { FlowHead } from "./FlowLayout";
import { FlowPreview, FlowPreviewStrip, PreviewLine } from "./FlowPreview";
import { RecommendedTag } from "./Pill";
import { Section } from "./Section";
import { StepMarks } from "./StepMarks";
import { CheckCard, CheckRow, RadioCard, RadioCards, ToggleRow } from "./controls";
import { IconCopy, IconFolderOpen } from "./icons-actions";

afterEach(cleanup);

describe("FactPanel and CarryList", () => {
  it("says a choice's facts as a named list of label and value", () => {
    render(
      <FactPanel label="What happens">
        <Fact icon={IconCopy} label="Copies">
          Its MCP servers and permissions
        </Fact>
      </FactPanel>,
    );
    const panel = screen.getByLabelText("What happens");
    expect(panel.tagName).toBe("DL");
    expect(panel.dataset.kit).toBe("summary");
    expect(within(panel).getByRole("term").textContent).toBe("Copies");
    expect(within(panel).getByRole("definition").textContent).toBe("Its MCP servers and permissions");
  });

  it("lists what a copy takes and what it never takes, each a named list", () => {
    render(<CarryList label="What it copies" yes={{ label: "Copied", items: ["MCP servers", "Permissions", "Status line"] }} no={{ label: "Never copied", items: ["Sign-in", "History", "Caches"] }} />);
    const group = screen.getByRole("group", { name: "What it copies" });
    expect(group.dataset.kit).toBe("carry");
    const copied = within(group).getByRole("list", { name: "Copied" });
    const never = within(group).getByRole("list", { name: "Never copied" });
    expect(within(copied).getAllByRole("listitem").map((item) => item.textContent)).toEqual(["MCP servers", "Permissions", "Status line"]);
    expect(within(never).getAllByRole("listitem").map((item) => item.textContent)).toEqual(["Sign-in", "History", "Caches"]);
  });

  it("leaves out a side with nothing in it, and draws nothing when both are empty", () => {
    const { container, rerender } = render(<CarryList yes={{ label: "Copied", items: ["Permissions"] }} no={{ label: "Never copied", items: [] }} />);
    expect(screen.getByRole("list", { name: "Copied" })).toBeTruthy();
    expect(screen.queryByRole("list", { name: "Never copied" })).toBeNull();
    rerender(<CarryList yes={{ label: "Copied", items: [] }} no={{ label: "Never copied", items: [] }} />);
    expect(container.innerHTML).toBe("");
  });
});

describe("StepMarks", () => {
  it("names the step it is on, marks it current and the ones before it done", () => {
    render(<StepMarks steps={["Name it", "Sign in"]} step={1} testId="marks" />);
    const marks = screen.getByTestId("marks");
    expect(marks.dataset.kit).toBe("step-marks");
    expect(within(marks).getByText("Step 2 of 2: Sign in")).toBeTruthy();
    const items = within(marks).getAllByRole("listitem");
    expect(items[0]!.dataset.done).toBe("true");
    expect(items[1]!.getAttribute("aria-current")).toBe("step");
  });
});

describe("FlowHead", () => {
  it("is the step's heading with where it is above and why below", () => {
    render(
      <FlowHead eyebrow="Step 1 of 2" title="A fresh Claude Code app" as="h2" testId="fresh">
        Its own folder, apart from what you use now.
      </FlowHead>,
    );
    expect(screen.getByRole("heading", { level: 2, name: "A fresh Claude Code app" })).toBeTruthy();
    expect(screen.getByTestId("fresh-eyebrow").textContent).toBe("Step 1 of 2");
    expect(screen.getByTestId("fresh-why").textContent).toBe("Its own folder, apart from what you use now.");
  });

  it("shows no eyebrow or line when it has none", () => {
    render(<FlowHead title="Who leads" />);
    expect(screen.getByRole("heading", { level: 3, name: "Who leads" })).toBeTruthy();
    expect(screen.queryByTestId("flow-head-eyebrow")).toBeNull();
    expect(screen.queryByTestId("flow-head-why")).toBeNull();
  });
});

describe("FlowPreview", () => {
  it("is a named region: the result's line, a line each, the edited one lit, and what comes next", () => {
    render(
      <FlowPreview hero={{ title: "Side projects", sub: "Claude Code · not signed in yet" }} next="Next: sign in now, or later from Accounts">
        <PreviewLine icon={IconFolderOpen}>Its own folder, apart from work</PreviewLine>
        <PreviewLine icon={IconCopy} on>
          Settings from work: 3 kinds
        </PreviewLine>
      </FlowPreview>,
    );
    const preview = screen.getByRole("complementary", { name: "Preview" });
    expect(preview.dataset.kit).toBe("preview");
    expect(within(preview).getByText("Side projects")).toBeTruthy();
    const lines = within(preview).getAllByRole("listitem");
    expect(lines).toHaveLength(2);
    expect(lines[0]!.getAttribute("aria-current")).toBeNull();
    expect(lines[1]!.getAttribute("aria-current")).toBe("true");
    expect(within(preview).getByTestId("flow-preview-card-next").textContent).toBe("Next: sign in now, or later from Accounts");
  });

  it("takes its name from its label (Looks like this)", () => {
    render(<FlowPreview label="Looks like this" hero={{ title: "AI Juggler", sub: "Add the export button asks you" }} />);
    expect(screen.getByRole("complementary", { name: "Looks like this" })).toBeTruthy();
    expect(screen.queryByRole("list")).toBeNull();
  });

  it("folds to one strip: the name, then the rest in one run", () => {
    render(<FlowPreviewStrip hero={{ title: "Side projects", pending: false }} summary="its own folder · settings from work" />);
    expect(screen.getByTestId("flow-preview-strip").textContent).toBe("Side projects · its own folder · settings from work");
  });
});

describe("RecommendedTag", () => {
  it("says Recommended as the kit's accent tag", () => {
    render(<RecommendedTag testId="rec" />);
    const tag = screen.getByTestId("rec");
    expect(tag.textContent).toBe("Recommended");
    expect(tag.dataset.kit).toBe("recommended");
    expect(tag.className).toContain("bg-accent-soft");
  });
});

describe("the kit marks (VALIDATION N6)", () => {
  it("marks each kit control, so a rich screen's check can find them", () => {
    render(
      <Section title="Choices">
        <RadioCards label="Lead" value="a" onChange={() => {}}>
          <RadioCard value="a" title="Claude Code" />
        </RadioCards>
        <CheckCard checked={false} onChange={() => {}} title="Codex" />
        <ToggleRow icon={IconCopy} title="Hold notifications at night" checked onChange={() => {}} />
        <CheckRow icon={IconCopy} title="Copy settings from work" checked={false} onChange={() => {}} />
      </Section>,
    );
    expect(screen.getByRole("radio", { name: "Claude Code" }).closest("[data-kit]")?.getAttribute("data-kit")).toBe("radio-card");
    expect(screen.getByRole("checkbox", { name: "Codex" }).closest("[data-kit]")?.getAttribute("data-kit")).toBe("check-card");
    expect(screen.getByRole("switch", { name: "Hold notifications at night" }).closest("[data-kit]")?.getAttribute("data-kit")).toBe("toggle-row");
    expect(screen.getByRole("checkbox", { name: "Copy settings from work" }).closest("[data-kit]")?.getAttribute("data-kit")).toBe("check-row");
    expect(screen.getByRole("heading", { name: "Choices" }).closest("[data-kit]")?.getAttribute("data-kit")).toBe("section");
  });
});
