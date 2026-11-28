/**
 * AJ-E1605 R7: a ZCode App's page never says it runs in a terminal: ZCode's
 * app ships no terminal UI, so its sessions run through its app server,
 * and the page says that in its runtime's own words. Every other CLI App
 * still says it runs in a terminal.
 */
import { describe, expect, it } from "vitest";
import { appFactParts } from "./AppPage";
import { previewTools } from "../../lib/ipc/tools";

const NOW = Date.now();
const cli = (tool: string) => ({ kind: "cli" as const, tool, app: `${tool} CLI`, place: null });

describe("how a CLI App's sessions run, on its page", () => {
  it("a tool with no terminal says how its sessions run instead", () => {
    const zcode = previewTools().find((tool) => tool.id === "zcode")?.runtime;
    expect(zcode?.terminal).toBe(false);
    expect(appFactParts(cli("zcode"), NOW, zcode && !zcode.terminal ? zcode.label : null)).toEqual(["runs through ZCode's app server"]);
  });

  it("a tool with a terminal, driven or not, still runs in a terminal", () => {
    for (const id of ["claude-code", "codex", "muse-code", "kimi-code"]) {
      const runtime = previewTools().find((tool) => tool.id === id)?.runtime;
      expect(runtime?.terminal ?? true).toBe(true);
      expect(appFactParts(cli(id), NOW, runtime && !runtime.terminal ? runtime.label : null)).toEqual(["runs in a terminal"]);
    }
  });
});
