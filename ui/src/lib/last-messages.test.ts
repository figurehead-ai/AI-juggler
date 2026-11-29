// 0.5.3 SU1 walk: turning Last messages on or off reads Home's feed again at once.
import { afterEach, describe, expect, it, vi } from "vitest";
import * as paged from "./paged";
import * as settings from "./ipc/settings";
import { LAST_MESSAGES_EVENT, setShowLastMessages } from "./last-messages";

afterEach(() => vi.restoreAllMocks());

describe("the Last messages switch", () => {
  it("stores the choice, tells listeners, and reads Home's feed again at once", async () => {
    const set = vi.spyOn(settings, "appSettingSet").mockResolvedValue(undefined);
    const refresh = vi.spyOn(paged, "refreshPaged").mockImplementation(() => undefined);
    const heard: boolean[] = [];
    const listen = (event: Event) => {
      if (event instanceof CustomEvent && typeof event.detail === "boolean") heard.push(event.detail);
    };
    window.addEventListener(LAST_MESSAGES_EVENT, listen);
    await setShowLastMessages(true);
    await setShowLastMessages(false);
    window.removeEventListener(LAST_MESSAGES_EVENT, listen);
    expect(set.mock.calls).toEqual([["show_last_messages", ""], ["show_last_messages", "0"]]);
    expect(heard).toEqual([true, false]);
    expect(refresh.mock.calls).toEqual([["home-feed:"], ["home-feed:"]]);
  });
});
