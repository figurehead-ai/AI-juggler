/**
 * 0.5.5 J22: an App and a project a count named are records of their own:
 * each row says its kind (never "Account"); BotHost opens its page.
 */
import { describe, expect, it } from "vitest";
import { R } from "../preview/bot";
import { rowPlace } from "./bot-words";
import type { BotRowInfo } from "../types/generated/BotRowInfo";

describe("an App or a project as a record", () => {
  it("says its kind", () => {
    const app: BotRowInfo = { ...R.web, kind: "app", id: "a-1", title: "Claude Code · work", state: null };
    expect(rowPlace(app)).toBe("App");
    expect(rowPlace({ ...app, kind: "project", title: "shop" })).toBe("Project");
    expect(rowPlace({ ...app, kind: "pool", title: "Team" })).toBe("Pool");
  });

});
