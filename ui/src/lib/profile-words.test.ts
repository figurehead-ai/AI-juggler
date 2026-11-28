// 0.5.3 H16: a profile in the rail's words ("Work Max"), never its folder's id ("work-max").
import { describe, expect, it } from "vitest";
import { profileWords } from "./app-name";
import { postAuthor } from "./feed-story";
import type { FeedItemInfo } from "./ipc/feed";

const places = [
  { app_id: "claude-app", instance: "work-max", profile: "Work Max" },
  { app_id: "claude-app", instance: "personal", profile: "Personal" },
  { app_id: "claude-app", instance: null, profile: null },
];

describe("H16 profile words", () => {
  it("name a desktop App's profile as the rail does, by its remembered place", () => {
    expect(profileWords("app:claude-app:work-max", "work-max", places)).toBe("Work Max");
    expect(profileWords("app:claude-app:personal", "personal", places)).toBe("Personal");
  });

  it("keep the label the item came with when no place matches, or none is read yet", () => {
    expect(profileWords("app:claude-app:lab", "lab", places)).toBe("lab");
    expect(profileWords("app:claude-app:work-max", "work-max", null)).toBe("work-max");
    // A CLI App's label is its Account's name already.
    expect(profileWords("cli:acct-1", "Work Max", places)).toBe("Work Max");
    expect(profileWords(null, "", places)).toBeNull();
  });

  it("a feed post's author carries the display name", () => {
    const author: FeedItemInfo["author"] = { kind: "app", name: null, provider: "claude-code", folder: "acct-1", folder_label: "work-max", desktop: true, app: "app:claude-app:work-max" };
    expect(postAuthor({ author, kind: "finished" }, places).place).toBe("Work Max");
    expect(postAuthor({ author, kind: "finished" }).place).toBe("work-max");
  });
});
