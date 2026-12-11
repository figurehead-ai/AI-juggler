/**
 * AJ-E3511 (D-78): Settings › The Floor, as the approved wireframe draws
 * it — few choices with defaults that work, depth under More. Every
 * setting is a `floor.*` key; an open Floor reads a change at once. Apps
 * per floor moves areas on in order; Motion follows the system's Reduce
 * motion unless set; Re-create asks first (`RecreateSheet`).
 */
import { useEffect, useState, type JSX } from "react";
import { Button } from "../../components/primitives";
import { Disclosure, Segmented } from "../../components/controls";
import { showToast } from "../../components/Toast";
import { errorText } from "../../lib/bridge";
import { floorAppHiddenSet, floorRecreate, floorResetView, floorSettings, floorSettingSet, type FloorSettingsInfo } from "../../lib/ipc/floor-controls";
import { floorSnapshot, type FloorApp } from "../../lib/ipc/floor";
import { Pane, PaneSection, SettingRow, SwitchRow } from "./parts";
import { RecreateSheet } from "./RecreateSheet";
import { IconAppearance, IconClock } from "../../components/icons-menu";
import { IconBoard, IconFloor } from "../../components/icons-places";
import { IconFit, IconTidy } from "../../components/icons-canvas";
import { MACHINE_WORD, SYSTEM_NAME } from "../../lib/machine-words";
import { useKeys } from "../../lib/use-keys";
import { IconPin } from "../../components/icons";
import { IconPlay } from "../../components/icons-controls";

type Motion = "system" | "full" | "calm" | "off";
/** What each look gives, and that Full resolution costs a little more
 * while animating (D-80 measured about 2.7% of a core against Pixel art's 2%). */
const DETAIL_WORDS = `Pixel art: the Floor's own look, in big pixels. Full resolution: smooth edges, and a little more of your ${MACHINE_WORD}'s power while things move.`;
const MOTIONS: { value: Motion; label: string }[] = [
  { value: "system", label: "Follow the system" },
  { value: "full", label: "Full" },
  { value: "calm", label: "Calm" },
  { value: "off", label: "Off" },
];

// D-80: how the Floor is drawn.
type Detail = "pixel" | "full";
const DETAILS: { value: Detail; label: string }[] = [
  { value: "pixel", label: "Pixel art" },
  { value: "full", label: "Full resolution" },
];

export function FloorPane({ anchor }: { anchor?: string }): JSX.Element {
  const [settings, setSettings] = useState<FloorSettingsInfo | null>(null);
  const floorKeys = useKeys("floor");
  const [apps, setApps] = useState<FloorApp[]>([]);
  const [asking, setAsking] = useState(false);
  useEffect(() => {
    void floorSettings().then(setSettings, () => setSettings(null));
    void floorSnapshot().then((snapshot) => setApps(snapshot.apps), () => setApps([]));
  }, []);
  const set = (key: string, value: string) =>
    void floorSettingSet(key, value).then(setSettings, (cause: unknown) => showToast({ id: "floor-setting", tone: "warning", message: errorText(cause) }));
  const nameOf = (id: string) => apps.find((app) => app.id === id)?.name ?? id;
  const perFloor = settings?.apps_per_floor ?? 10;
  return (
    <Pane id="the-floor" title="The Floor" anchor={anchor}>
      <p className="-mt-3 max-w-[70ch] text-meta text-ink-2">Your Apps and sessions drawn as an office: each App an area, each session a person at a desk. It opens in its own window.</p>
      <PaneSection id="floor-opening" title="Opening" footer="When the Floor's window opens, and whether it stays above your other windows.">
        <SwitchRow icon={IconFloor}
          title="Open the Floor when AI Juggler starts"
          description={`Off: the Floor opens only when you open it (${floorKeys.words}).`}
          checked={settings?.open_at_start ?? false}
          disabled={!settings}
          onChange={(on) => set("floor.open_at_start", on ? "on" : "off")}
          testId="floor-open-at-start"
        />
        <SwitchRow icon={IconPin}
          title="Keep it on top"
          description="The Floor's window stays above your other windows."
          checked={settings?.on_top ?? false}
          disabled={!settings}
          onChange={(on) => set("floor.on_top", on ? "on" : "off")}
          testId="floor-on-top"
        />
      </PaneSection>
      <PaneSection id="floor-office" title="The office" footer="How the office is laid out and drawn; nothing here changes your apps or sessions.">
        <SettingRow icon={IconBoard}
          title="Apps per floor"
          description="How many Apps share one floor (4 to 16). Fewer means more floors; the Apps keep their order."
          testId="floor-per-floor"
          control={
            <span className="flex items-center gap-1" role="group" aria-label="Apps per floor">
              <Button size="sm" variant="secondary" disabled={!settings || perFloor <= 4} aria-label="Fewer Apps per floor" onClick={() => set("floor.apps_per_floor", String(perFloor - 1))}>
                −
              </Button>
              <output className="w-8 text-center text-body tabular-nums text-ink" aria-live="polite" data-testid="floor-per-floor-value">
                {perFloor}
              </output>
              <Button size="sm" variant="secondary" disabled={!settings || perFloor >= 16} aria-label="More Apps per floor" onClick={() => set("floor.apps_per_floor", String(perFloor + 1))}>
                +
              </Button>
            </span>
          }
        />
        <SettingRow icon={IconPlay}
          title="Motion"
          description={`Follow the system: Full, or Off when Reduce motion is on in ${SYSTEM_NAME}. Full: people type and walk. Calm: slower, no one walks. Off: nothing moves.`}
          testId="floor-motion"
          control={<Segmented label="Motion" value={(settings?.motion ?? "system") as Motion} segments={MOTIONS} onChange={(value) => set("floor.motion", value)} testId="floor-motion-choice" />}
        />
        <SettingRow icon={IconAppearance}
          title="Look"
          description={DETAIL_WORDS}
          testId="floor-detail"
          control={<Segmented label="Look" value={(settings?.detail ?? "pixel") as Detail} segments={DETAILS} onChange={(value) => set("floor.detail", value)} testId="floor-detail-choice" />}
        />
        <SwitchRow icon={IconClock}
          title="Unused Apps gather dust"
          description="A closed App's area goes dark. On: the longer it's unused, the darker it gets, with dust sheets after a week and nearly dark after a month. Off: it only dims."
          checked={settings?.decay ?? true}
          disabled={!settings}
          onChange={(on) => set("floor.decay", on ? "on" : "off")}
          testId="floor-decay"
        />
        <SettingRow icon={IconFit}
          title="Reset the view"
          description="The camera back to the first floor, as when the Floor opens."
          testId="floor-reset-view"
          control={
            <Button size="sm" variant="secondary" onClick={() => void floorResetView().then(() => showToast({ id: "floor-reset", message: "The Floor is back on its first floor." }))}>
              Reset
            </Button>
          }
        />
        <SettingRow icon={IconTidy}
          title="Re-create the office"
          description="A new look and layout for every area, in the same order."
          testId="floor-recreate"
          control={
            <Button size="sm" variant="secondary" onClick={() => setAsking(true)} data-testid="floor-recreate-open">
              Re-create…
            </Button>
          }
        />
      </PaneSection>
      {settings && settings.hidden.length > 0 && (
        <Disclosure summary={`More: Apps hidden from the Floor (${settings.hidden.length})`} testId="floor-hidden">
          {/* AJ-E3612 (PAT-SURF): a section's card by its tone, rows apart by space. */}
          <ul className="mt-2 flex flex-col gap-0.5 rounded-card bg-surface p-1.5 inset-ring-1 inset-ring-frame">
            {settings.hidden.map((id) => (
              <li key={id} className="flex items-center gap-3 rounded-[10px] px-3 py-2" data-testid="floor-hidden-app">
                <span className="min-w-0 flex-1 truncate text-body text-ink">{nameOf(id)}</span>
                <Button size="sm" variant="secondary" onClick={() => void floorAppHiddenSet(id, false).then(setSettings)}>
                  Show on the Floor
                </Button>
              </li>
            ))}
          </ul>
        </Disclosure>
      )}
      {asking && (
        <RecreateSheet
          example={apps[0]?.name ?? null}
          onCancel={() => setAsking(false)}
          onConfirm={() => {
            setAsking(false);
            void floorRecreate().then(
              () => showToast({ id: "floor-recreated", message: "The office is re-created: every area has a new look, in the same order." }),
              (cause: unknown) => showToast({ id: "floor-recreated", tone: "warning", message: `Nothing changed: ${errorText(cause)}` }),
            );
          }}
        />
      )}
    </Pane>
  );
}
