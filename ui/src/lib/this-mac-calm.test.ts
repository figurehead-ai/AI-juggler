/**
 * AJ-E3610 (D-117): This Mac and Processes, calm. The Mac's level is the
 * attention scale's (plenty calm and grey, tight L2 amber, under pressure
 * L3 red), a gauge takes a level only from its own reason, and a process's
 * state carries its level with its glyph's hue: left behind a quiet note,
 * a stop that didn't take broken, never the accent.
 */
import { describe, expect, it } from "vitest";
import { machineStatus, reasonLevel } from "./machine";
import { attentionLevel } from "./attention";
import { processState, STATE_FILTERS } from "./process-states";
import { mockMachineHealth } from "../preview/machine";
import { mockThisMac } from "../preview/this-mac";

const NOW = 1_728_800_000_000;
const mac = (level: "plenty" | "tight" | "pressure") => mockThisMac([], mockMachineHealth(level, NOW));

describe("This Mac's level", () => {
  it("is calm and grey with plenty of room, amber when tight, red under pressure", () => {
    expect(machineStatus(mac("plenty"))).toMatchObject({ attention: 0, tone: "text-muted", dot: "bg-faint", calm: true });
    expect(machineStatus(mac("tight"))).toMatchObject({ attention: 2, tone: "text-warning", calm: false });
    expect(machineStatus(mac("pressure"))).toMatchObject({ attention: 3, tone: "text-danger", calm: false });
    // The one rule's: the Mac at critical pressure is broken, under pressure it needs you.
    expect(machineStatus(mac("pressure"))!.attention).toBe(attentionLevel({ need: "room", critical: true }));
    expect(machineStatus(mac("tight"))!.attention).toBe(attentionLevel({ need: "room" }));
  });

  it("colours a gauge only from its own reason", () => {
    expect(reasonLevel(mac("plenty"), ["cpu"])).toBe(0);
    expect(reasonLevel(mac("plenty"), ["swap"])).toBe(0);
    // Tight: memory pressure and a growing swap; the processor is fine.
    expect(reasonLevel(mac("tight"), ["cpu"])).toBe(0);
    expect(reasonLevel(mac("tight"), ["swap"])).toBe(2);
    // Under pressure: the swap at pressure, the processor tight.
    expect(reasonLevel(mac("pressure"), ["swap"])).toBe(3);
    expect(reasonLevel(mac("pressure"), ["cpu"])).toBe(2);
  });
});

describe("a process's state", () => {
  it("carries its level: left behind a note, a stop that didn't take broken, the rest calm", () => {
    expect(processState("left_behind").level).toBe(attentionLevel({ need: "leftovers" }));
    expect(processState("left_behind_closed").level).toBe(1);
    expect(processState("didnt_stop").level).toBe(attentionLevel({ need: "switch_failed" }));
    for (const word of ["working", "idle", "zombie", "wont_touch", "picked_up", "ended"]) expect(processState(word).level, word).toBe(0);
  });

  it("puts a hue only on a glyph that needs one: a working teal, a failed stop red, a note quiet", () => {
    const tones = Object.fromEntries([...STATE_FILTERS, "ended"].map((word) => [word, processState(word).tone]));
    expect(tones).toEqual({ left_behind: "neutral", left_behind_closed: "neutral", didnt_stop: "danger", zombie: "neutral", wont_touch: "neutral", picked_up: "neutral", working: "live", idle: "neutral", ended: "neutral" });
  });
});
