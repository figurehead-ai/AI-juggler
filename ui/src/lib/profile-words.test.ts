// 0.5.3 H16: a profile in the rail's words ("Work Max"), never its folder's id ("work-max").
import { describe, expect, it } from "vitest";
import { profileWords } from "./app-name";
import { postAuthor } from "./feed-story";
import type { FeedItemInfo } from "./ipc/feed";

// As the backend keys them: an App's id is its remembered place's id,
// `app:<host>:<the profile's folder>` (`entities::desktop_app_id`); the
// place's `instance` is only the folder's short name.
const WORK = "app:claude-app:/Users/you/Library/Application Support/ClaudeProfiles/work-max";
const PERSONAL = "app:claude-app:/Users/you/Library/Application Support/ClaudeProfiles/personal";
const places = [
  { id: WORK, app_id: "claude-app", instance: "work-max", profile: "Work Max" },
  { id: PERSONAL, app_id: "claude-app", instance: "personal", profile: "Personal" },
  { id: "app:claude-app:", app_id: "claude-app", instance: null, profile: null },
];

describe("H16 profile words", () => {
  it("name a desktop App's profile as the rail does, by its remembered place's id", () => {
    expect(profileWords(WORK, "work-max", places)).toBe("Work Max");
    expect(profileWords(PERSONAL, "personal", places)).toBe("Personal");
  });

  it("never match a key's folder against a place's short instance name (the SU1 walk's gallery)", () => {
    // The first cut compared "…/ClaudeProfiles/work-max" to "work-max" and
    // so never matched a real key; a short key isn't a place's id either.
    expect(profileWords("app:claude-app:work-max", "work-max", places)).toBe("work-max");
  });

  it("keep the label the item came with when no place matches, or none is read yet", () => {
    expect(profileWords("app:claude-app:/Users/you/Library/Application Support/ClaudeProfiles/lab", "lab", places)).toBe("lab");
    expect(profileWords(WORK, "work-max", null)).toBe("work-max");
    // A CLI App's label is its Account's name already.
    expect(profileWords("cli:acct-1", "Work Max", places)).toBe("Work Max");
    expect(profileWords(null, "", places)).toBeNull();
  });

  it("a feed post's author carries the display name", () => {
    const author: FeedItemInfo["author"] = { kind: "app", name: null, provider: "claude-code", folder: "acct-1", folder_label: "work-max", desktop: true, app: WORK };
    expect(postAuthor({ author, kind: "finished" }, places).place).toBe("Work Max");
    expect(postAuthor({ author, kind: "finished" }).place).toBe("work-max");
  });
});
