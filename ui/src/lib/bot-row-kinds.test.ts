/**
 * 0.5.5 J22: an App and a project a count named are records of their own:
 * each row says its kind (never "Account"); BotHost opens its page.
 */
import { describe, expect, it } from "vitest";
import { R } from "../preview/bot";
import { rowPlace, stateSub } from "./bot-words";
import type { BotRowInfo } from "../types/generated/BotRowInfo";

describe("an App or a project as a record", () => {
  it("says its kind", () => {
    const app: BotRowInfo = { ...R.web, kind: "app", id: "a-1", title: "Claude Code · work", state: null };
    expect(rowPlace(app)).toBe("App");
    expect(rowPlace({ ...app, kind: "project", title: "shop" })).toBe("Project");
    expect(rowPlace({ ...app, kind: "pool", title: "Team" })).toBe("Pool");
  });

  // 0.5.11 (item 7): a habit Bot noticed, linked by the last resort, is
  // Bot's memory, never the user's own note; it says no "you said".
  it("says a noticed habit is Bot's", () => {
    const habit: BotRowInfo = { ...R.web, kind: "memory", id: "pattern:x", title: "You opened project “web” 16 times", state: null, memory_key: "pattern:x", noticed: true, at_ms: Date.now() };
    expect(rowPlace(habit)).toBe("What Bot remembers · Bot noticed");
    expect(stateSub(habit, Date.now())).toBe("");
    expect(rowPlace({ ...habit, noticed: false })).toBe("What Bot remembers · your note");
  });

});
