/**
 * AJ-E3834 — how the panel shows now (docked beside the page, or floating
 * over it), for Bot's header pin. Absent (`null`) where Bot isn't the
 * panel (the Bot page): no pin there.
 */
import { createContext } from "react";
import type { BotDocking } from "../../lib/bot-store";

export const BotDockingNow = createContext<BotDocking | null>(null);
