/**
 * AJ-E1605 R7: ZCode's app ships no terminal (its sessions run through
 * its app server), so its App is named and marked as the app it is
 * ("ZCode · GLM Pro", the Desktop mark), never "ZCode CLI" with a CLI
 * chip. From its adapter's data (the tools catalog's runtime), never a
 * branch on its id; every other tool's App is unchanged.
 */
import { cleanup, render, screen } from "@testing-library/react";
import { afterEach, describe, expect, it } from "vitest";
import { cliAppName, cliAppWord } from "./app-name";
import { hasTerminal } from "./tools";
import { previewTools } from "./ipc/tools";
import { AppKindBadge } from "../components/AppKindBadge";

afterEach(cleanup);

describe("an App whose tool has no terminal", () => {
  it("is named as its app, and every other tool's App stays a CLI", () => {
    expect(hasTerminal("zcode")).toBe(false);
    expect(cliAppWord("zcode")).toBe("ZCode");
    expect(cliAppName("zcode", "GLM Pro")).toBe("ZCode · GLM Pro");
    const others = previewTools().filter((tool) => tool.id !== "zcode");
    expect(others.length).toBeGreaterThan(3);
    for (const tool of others) {
      expect(hasTerminal(tool.id)).toBe(true);
      expect(cliAppWord(tool.id)).toMatch(/ CLI$/);
    }
    // An unknown tool, or none, has a terminal.
    expect(hasTerminal("some-new-tool")).toBe(true);
    expect(hasTerminal(null)).toBe(true);
  });

  it("is marked Desktop, never CLI; the others keep the CLI mark", () => {
    render(<AppKindBadge kind="cli" tool="zcode" variant="chip" />);
    expect(screen.getByTestId("app-kind").dataset.kind).toBe("desktop");
    expect(screen.getByTestId("app-kind-word").textContent).toBe("Desktop");
    cleanup();
    for (const tool of ["claude-code", "codex", "kimi-code", "grok-build", "opencode", "hermes", "muse-code", null]) {
      render(<AppKindBadge kind="cli" tool={tool} variant="chip" />);
      expect(screen.getByTestId("app-kind").dataset.kind).toBe("cli");
      expect(screen.getByTestId("app-kind-word").textContent).toBe("CLI");
      cleanup();
    }
    // A desktop App stays one, whatever its tool.
    render(<AppKindBadge kind="desktop" tool="claude-code" variant="chip" />);
    expect(screen.getByTestId("app-kind").dataset.kind).toBe("desktop");
  });
});
