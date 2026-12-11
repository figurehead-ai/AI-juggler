/**
 * 0.5.8 privacy fix (#37 and the latent rows): a cloud feature that isn't
 * shown is never consented. Find my Macs, Alerts when you're away, Sync
 * config across Macs and Transcript vault are unshipped: hidden even when
 * figurehead.ai marks them available, never on by default, never sent on
 * by "Turn on selected" or by a later toggle, and a stored yes from before
 * is withdrawn on the next save.
 */
import { act, cleanup, fireEvent, render } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import { Connected, Consent, choicesToSave, consentDefaults, shownFeatures } from "./FigureheadCloudParts";
import type { CloudFeatureInfo } from "../types/generated/CloudFeatureInfo";
import type { FigureheadStatusInfo } from "../types/generated/FigureheadStatusInfo";

const HIDDEN = ["fleetDiscovery", "alerts", "configSync", "transcriptVault"] as const;
const SHOWN = ["cloudBackup", "usageSync"] as const;

/** Every known feature, available and included, as figurehead.ai might mark them. */
const features = (on: boolean): CloudFeatureInfo[] =>
  [...SHOWN, ...HIDDEN].map((key) => ({ key, access: "included", tier: "free", on }));

const status = (on: boolean): FigureheadStatusInfo => ({
  state: "linked",
  email: "you@example.com",
  plan: "Free",
  device_name: "Studio Mac",
  features: features(on),
  link: null,
  refreshed_at_ms: 1,
  offline: false,
  notice: null,
  consent_version: on ? 1 : 0,
  consent_current: 1,
});

/** The browser mock's call log (the seams the IPC mock reads). */
const fleetCalls = (): string[] => {
  const calls: unknown = Reflect.get(window, "__AIJ_FLEET_CALLS__");
  return Array.isArray(calls) ? calls.filter((c): c is string => typeof c === "string") : [];
};

afterEach(cleanup);
beforeEach(() => {
  Reflect.deleteProperty(window, "__AIJ_FIGUREHEAD__");
  Reflect.deleteProperty(window, "__AIJ_FLEET_CALLS__");
});

describe("cloud consent never covers a hidden feature", () => {
  it("hides every unshipped feature, even when figurehead.ai marks it available", () => {
    expect(shownFeatures(features(false)).map((f) => f.key)).toEqual([...SHOWN]);
  });

  it("no default turns a hidden feature on", () => {
    const defaults = consentDefaults(features(false));
    for (const key of HIDDEN) expect(defaults[key]).toBe(false);
    expect(defaults.cloudBackup).toBe(true);
  });

  it("a save sends every hidden feature off, whatever was chosen", () => {
    const all = Object.fromEntries([...SHOWN, ...HIDDEN].map((key) => [key, true]));
    const saved = choicesToSave(all);
    for (const key of HIDDEN) expect(saved[key]).toBe(false);
    for (const key of SHOWN) expect(saved[key]).toBe(true);
  });

  it("Turn on selected consents only to rows on screen", () => {
    let sent: Record<string, boolean> | null = null;
    const view = render(<Consent status={status(false)} busy={false} onSave={(next) => (sent = next)} />);
    for (const key of HIDDEN) expect(view.container.querySelector(`[data-key="${key}"]`)).toBeNull();
    fireEvent.click(view.getByTestId("cloud-turn-on"));
    expect(sent).not.toBeNull();
    const on = Object.entries(sent ?? {}).filter(([, yes]) => yes).map(([key]) => key);
    expect(on).toEqual(["cloudBackup"]);
  });

  it("a later toggle withdraws a stored yes to a hidden feature", async () => {
    Reflect.set(window, "__AIJ_FIGUREHEAD__", status(true));
    const view = render(
      <Connected
        status={status(true)}
        busy={false}
        run={async (action) => {
          await action();
        }}
      />,
    );
    await act(async () => {
      fireEvent.click(view.container.querySelector<HTMLButtonElement>('[data-key="cloudBackup"] [role="switch"]')!);
    });
    const last = fleetCalls().filter((c) => c.startsWith("fh-choices:")).at(-1);
    expect(last).toBeDefined();
    for (const key of HIDDEN) expect(last ?? "").not.toContain(key);
  });
});
