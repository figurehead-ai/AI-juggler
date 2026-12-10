/**
 * 0.5.4 H42: whether Bot's helper is set up is read again once its entry
 * is primed or asked (Check this Mac, Turn on), not only when the view
 * opens; the Models rows kept "Waiting" until the page reopened.
 */
import { act, renderHook, waitFor } from "@testing-library/react";
import { afterEach, describe, expect, it } from "vitest";
import { useHelperSetUp } from "./helper-setup";
import { osPromptPrime } from "./ipc/os-prompts";

const HELPER = (primed: boolean) => ({
  id: "helper", title: "Start Bot's AI", why: "", system_says: "", click: "", if_declined: "", offered_again: "", needed: true,
  status: "not_asked", primed, change_later: null, background: "", never_shown: false, dialog: null, dialog_follows: false, places: [],
});

afterEach(() => Reflect.deleteProperty(window, "__AIJ_OS_PROMPTS__"));

describe("0.5.4 H42 — the helper's state follows its priming", () => {
  it("reads again after the helper's entry is primed", async () => {
    Reflect.set(window, "__AIJ_OS_PROMPTS__", [HELPER(false)]);
    const { result } = renderHook(() => useHelperSetUp());
    await waitFor(() => expect(result.current).toBe(false));
    Reflect.set(window, "__AIJ_OS_PROMPTS__", [HELPER(true)]);
    await act(async () => {
      await osPromptPrime("helper");
    });
    await waitFor(() => expect(result.current).toBe(true));
  });

  it("another entry's priming reads nothing again", async () => {
    Reflect.set(window, "__AIJ_OS_PROMPTS__", [HELPER(false)]);
    const { result } = renderHook(() => useHelperSetUp());
    await waitFor(() => expect(result.current).toBe(false));
    Reflect.set(window, "__AIJ_OS_PROMPTS__", [HELPER(true)]);
    await act(async () => {
      await osPromptPrime("notifications");
    });
    expect(result.current).toBe(false);
  });
});
