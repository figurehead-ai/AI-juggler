/**
 * The menu-bar item's menu as the Rust builder makes it
 * (`crates/juggler-app/src/features/notifications/tray.rs` `build`, its
 * JSON kept by the builder's own tests), drawn like the system's own menu
 * for the gallery and the review page (the system draws the real one).
 *
 * AJ-E3615 (D-117): a need's row carries its level's mark as the native
 * menu draws it (`tray.rs` `mark_rgba`): an amber dot at L2, a hollow ring
 * when AI Juggler only infers it, a red ✕ at L3; the icon wears the alert
 * mark (`alert`): red while something is broken, amber while something
 * waits that the user asked to be told about. The hues are the native
 * menu's own (`tray.rs` `AMBER` and `RED`, 3:1 on light and dark menus).
 * A menu written before the pass has no marks and no alert; it draws as
 * it was.
 */
interface TrayLine {
  type: "heading" | "item" | "note" | "separator" | "need";
  id?: string;
  text?: string;
  /** A need's attention level (2 or 3). */
  level?: number;
  /** An inferred need (a hollow ring). */
  probably?: boolean;
}

export interface TrayMenu {
  title: string | null;
  tooltip: string;
  /** The icon's alert mark (AJ-E3615); absent before the pass. */
  alert?: "none" | "needs" | "broken";
  lines: TrayLine[];
}

/** The native menu's mark hues (`tray.rs`). */
const TRAY_AMBER = "#b8770f";
const TRAY_RED = "#e5484d";

function escape(text: string): string {
  return text.replace(/&/g, "&amp;").replace(/</g, "&lt;").replace(/>/g, "&gt;").replace(/"/g, "&quot;");
}

/** The menu, open under its icon, as a page. */
export function trayPage(menu: TrayMenu, theme: "dark" | "light"): string {
  const dark = theme === "dark";
  const lines = menu.lines
    .map((line) => {
      const text = escape(line.text ?? "");
      if (line.type === "separator") return `<li role="separator" class="sep"></li>`;
      if (line.type === "heading") return `<li role="none" class="head">${text}</li>`;
      if (line.type === "note") return `<li role="none" class="note">${text}</li>`;
      if (line.type === "need") {
        return `<li role="menuitem" class="item need" data-testid="tray-need" data-level="${line.level ?? 2}"><span class="mark" aria-hidden="true" data-level="${line.level ?? 2}" data-probably="${line.probably === true}"></span>${text}</li>`;
      }
      return `<li role="menuitem" class="item" data-testid="tray-item">${text}</li>`;
    })
    .join("");
  const alert = menu.alert && menu.alert !== "none" ? `<span class="alert" data-testid="tray-alert" data-alert="${menu.alert}" aria-hidden="true"></span>` : "";
  return `<!doctype html><html lang="en"><head><meta charset="utf-8"><title>The menu-bar item</title><style>
    body{margin:0;font:13px -apple-system,"Segoe UI",sans-serif;background:${dark ? "#1e1e22" : "#e9e9ee"};color:${dark ? "#ececec" : "#1d1d1f"}}
    .bar{height:26px;display:flex;justify-content:flex-end;align-items:center;gap:14px;padding:0 14px;background:${dark ? "#2a2a2e" : "#f6f6f8"};border-bottom:1px solid ${dark ? "#000" : "#ccc"}}
    .tray{display:flex;align-items:center;gap:4px;padding:1px 7px;border-radius:5px;background:${dark ? "#ffffff26" : "#0000001a"};font-weight:600}
    .icon{position:relative;display:block;width:14px;height:14px}
    .dot{display:block;width:14px;height:14px;border-radius:4px;background:linear-gradient(135deg,#7c7cf4,#22d3ee)}
    .alert{display:block;position:absolute;right:-2px;bottom:-2px;width:7px;height:7px;border-radius:50%;box-shadow:0 0 0 1.5px ${dark ? "#3a3a3e" : "#e2e2e6"}}
    .alert[data-alert="broken"]{background:${TRAY_RED}}.alert[data-alert="needs"]{background:${TRAY_AMBER}}
    ul{list-style:none;margin:6px 0 0;padding:5px;width:340px;position:absolute;right:60px;top:26px;border-radius:10px;background:${dark ? "#2c2c30" : "#ffffff"};box-shadow:0 12px 40px #0006;border:1px solid ${dark ? "#444" : "#ccc"}}
    li{padding:4px 10px;border-radius:5px}.item:hover{background:#3478f6;color:#fff}
    .need{display:flex;align-items:center;gap:8px}
    .mark{flex-shrink:0;width:7px;height:7px;border-radius:50%}
    .mark[data-level="2"]{background:${TRAY_AMBER}}.mark[data-level="2"][data-probably="true"]{background:transparent;box-shadow:inset 0 0 0 1.5px ${TRAY_AMBER}}
    .mark[data-level="3"]{width:8px;height:8px;border-radius:0;background:${TRAY_RED};-webkit-mask:url("data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 8 8'%3E%3Cpath d='M1 1l6 6M7 1L1 7' stroke='black' stroke-width='1.8' stroke-linecap='round'/%3E%3C/svg%3E") center / contain no-repeat;mask:url("data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 8 8'%3E%3Cpath d='M1 1l6 6M7 1L1 7' stroke='black' stroke-width='1.8' stroke-linecap='round'/%3E%3C/svg%3E") center / contain no-repeat}
    .head{font-size:12px;font-weight:600;color:${dark ? "#b3b3b8" : "#5a5a60"};padding-top:6px}
    .note{color:${dark ? "#b3b3b8" : "#5a5a60"}}.sep{height:1px;padding:0;margin:5px 8px;background:${dark ? "#4a4a50" : "#d6d6da"}}
  </style></head><body><main><div class="bar" aria-label="The menu bar"><span>Wi-Fi</span><span class="tray" title="${escape(menu.tooltip)}"><span class="icon"><span class="dot" aria-hidden="true"></span>${alert}</span>${menu.title ?? ""}</span><span>Tue 9:41</span></div>
  <ul role="menu" aria-label="AI Juggler">${lines}</ul></main></body></html>`;
}
