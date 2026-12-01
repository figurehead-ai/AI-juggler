/**
 * VALIDATION N1 (D-142, DESIGN-SYSTEM §4.2 DLG-1 to DLG-4, BTN-1): no
 * dialog's way out or first question is ever out of reach. The
 * maintainer, on the Move or Copy dialog, whose choices slid under its
 * top edge while its body scrolled: "The buttons should always be sticky
 * and can't be scrolled out of the way."
 *
 * Every dialog and sheet the gallery opens, each opened the way its
 * gallery spec opens it, at 1024×680 and 1280×800, dark and light. For
 * each (the frame, `[data-dialog-frame]`, else the dialog element):
 *  1. its box is inside the window;
 *  2. it has one header, one body and at most one footer
 *     (`data-dialog-part`, set by components/DialogFrame.tsx);
 *  3. the body scrolls (overflow-y auto or scroll); the frame and the
 *     overlay don't;
 *  4. with the body at its end, then its middle, the header's and the
 *     footer's boxes don't move (±1 px) and every footer button (and a
 *     flow's sticky actions, `data-dialog-actions`) is the topmost thing
 *     at its centre;
 *  5. a body that scrolls has a footer with a top border of 1 px or more,
 *     and carries `data-more` while it isn't at its end;
 *  6. the body never scrolls sideways;
 *  7. the first choice group (`[role=radiogroup]`, `[data-choices]`) is
 *     wholly inside the body's view on open (DLG-3);
 *  8. one main action where the footer offers a choice of buttons, never
 *     two: the filled primary (`data-primary`), or on a destructive
 *     confirm its danger button (`data-danger`, never the default).
 * And the reach the maintainer asked for: the title, the close and the
 * first field whole on open; the last field whole at the body's end (the
 * footer covers nothing).
 *
 * Writes docs/qa/evidence/design-system/dialog-fit.json (every dialog's
 * measurements). CI runs it in the accessibility gate's job
 * (scripts/a11y_gate.sh). It failed on 0.5.0's tree before DialogFrame:
 * "Copy settings into an app" at 1024×680, its Cancel and Copy cut by the
 * window's foot; "remove a worktree", its title cut by the session's side.
 */
import { expect, test, type Locator } from "@playwright/test";
import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { resolve } from "node:path";
import { DIALOG_CASES as CASES, openDialogCase, topDialog } from "./fixtures/dialog-cases";

const SIZES = [
  { width: 1024, height: 680 },
  { width: 1280, height: 800 },
];

type Measure = {
  problems: string[];
  facts: Record<string, unknown>;
};

/** N1's eight checks and the reach checks, at one scroll position. */
function measure(dialog: Locator, where: "open" | "end" | "middle"): Promise<Measure> {
  return dialog.evaluate((root, at) => {
    const problems: string[] = [];
    const describe = (el: Element): string =>
      el.getAttribute("data-testid") ?? el.getAttribute("aria-label") ?? `${el.tagName.toLowerCase()} “${(el.textContent ?? "").trim().slice(0, 32)}”`;
    const sized = (el: Element) => {
      const box = el.getBoundingClientRect();
      const style = getComputedStyle(el);
      return box.width > 0 && box.height > 0 && style.visibility !== "hidden" && style.display !== "none";
    };
    /** Why `el` isn't whole and reachable, or null. */
    const whole = (el: Element | undefined | null): string | null => {
      if (!el) return null;
      const box = el.getBoundingClientRect();
      if (box.width < 1 || box.height < 1) return "has no size";
      if (box.top < -0.5 || box.bottom > innerHeight + 0.5) return `outside the window (${Math.round(box.top)}…${Math.round(box.bottom)} of ${innerHeight})`;
      for (let up = el.parentElement; up && up !== document.body; up = up.parentElement) {
        const style = getComputedStyle(up);
        if (style.overflowY === "visible" && style.overflowX === "visible") continue;
        const edge = up.getBoundingClientRect();
        const top = edge.top + up.clientTop;
        const bottom = top + up.clientHeight;
        if (box.top < top - 0.5 || box.bottom > bottom + 0.5) return `cut by ${describe(up)} (${Math.round(box.top)}…${Math.round(box.bottom)} in ${Math.round(top)}…${Math.round(bottom)})`;
      }
      const inset = Math.max(0.5, Math.min(3, box.width / 2 - 0.5, box.height / 2 - 0.5));
      for (const [x, y] of [
        [box.left + inset, box.top + inset],
        [box.right - inset, box.top + inset],
        [box.left + inset, box.bottom - inset],
        [box.right - inset, box.bottom - inset],
        [(box.left + box.right) / 2, (box.top + box.bottom) / 2],
      ] as const) {
        const hit = document.elementFromPoint(x, y);
        if (!hit) return "nothing drawn at it";
        if (hit === el || el.contains(hit) || hit.contains(el) || el.closest("label")?.contains(hit)) continue;
        return `covered by ${describe(hit)}`;
      }
      return null;
    };
    const frame = root.querySelector<HTMLElement>("[data-dialog-frame]") ?? (root as HTMLElement);
    const parts = (name: string) => [...frame.querySelectorAll<HTMLElement>(`[data-dialog-part='${name}']`)].filter((part) => part.closest("[data-dialog-frame]") === (frame.matches("[data-dialog-frame]") ? frame : part.closest("[data-dialog-frame]")));
    const [header, body, footer] = [parts("header"), parts("body"), parts("footer")];
    const box = frame.getBoundingClientRect();
    // 1. Inside the window.
    if (box.top < -0.5 || box.left < -0.5 || box.bottom > innerHeight + 0.5 || box.right > innerWidth + 0.5)
      problems.push(`1: the dialog's box ${Math.round(box.left)},${Math.round(box.top)}–${Math.round(box.right)},${Math.round(box.bottom)} isn't inside ${innerWidth}×${innerHeight}`);
    // 2. One header, one body, at most one footer.
    if (header.length !== 1 || body.length !== 1 || footer.length > 1) problems.push(`2: parts header ${header.length}, body ${body.length}, footer ${footer.length}`);
    const scroller = body[0];
    const overlay = frame.closest("[data-dialog-overlay]") ?? frame.parentElement;
    // 3. Only the body scrolls.
    if (scroller && !/(auto|scroll)/.test(getComputedStyle(scroller).overflowY)) problems.push("3: the body doesn't scroll");
    for (const [name, el] of [["frame", frame], ["overlay", overlay]] as const)
      if (el && /(auto|scroll)/.test(getComputedStyle(el).overflowY) && el.scrollHeight > el.clientHeight + 1) problems.push(`3: the ${name} scrolls`);
    const scrolls = !!scroller && scroller.scrollHeight > scroller.clientHeight + 1;
    const atEnd = !scroller || scroller.scrollHeight - scroller.clientHeight - scroller.scrollTop <= 1;
    // 5. A divider and data-more while it scrolls.
    if (scrolls && footer[0] && parseFloat(getComputedStyle(footer[0]).borderTopWidth) < 1) problems.push("5: the footer has no top border while the body scrolls");
    if (scrolls && !atEnd && !scroller.hasAttribute("data-more")) problems.push("5: the body isn't marked data-more while more is below");
    // 6. Never sideways.
    if (scroller && scroller.scrollWidth > scroller.clientWidth + 1) problems.push(`6: the body scrolls sideways (${scroller.scrollWidth} in ${scroller.clientWidth})`);
    // 4. Every footer button (and a flow's sticky actions) reachable.
    const buttons = [...(footer[0]?.querySelectorAll("button") ?? []), ...frame.querySelectorAll("[data-dialog-actions] button")].filter(sized);
    for (const button of buttons) {
      const why = whole(button);
      if (why) problems.push(`4: ${at}: ${describe(button)} ${why}`);
    }
    // 7. The first choice group whole on open.
    if (at === "open" && scroller) {
      const group = scroller.querySelector("[role='radiogroup'], [data-choices]");
      const why = group && sized(group) ? whole(group) : null;
      if (why) problems.push(`7: the first choice group ${why}`);
    }
    // 8. One primary where the footer offers a choice of buttons.
    const primaries = [...frame.querySelectorAll("[data-primary], [data-danger]")].filter(sized).length;
    const choiceOfButtons = (footer[0]?.querySelectorAll("button").length ?? frame.querySelectorAll("[data-dialog-actions] button").length) >= 2;
    if (primaries > 1 || (choiceOfButtons && primaries !== 1)) problems.push(`8: ${primaries} main actions (filled primary or danger)`);
    // Reach: the title and close, the first field on open, the last at the end.
    const FIELD = "input:not([type='hidden']), select, textarea, [role='radio'], [role='checkbox'], [role='switch'], [role='combobox']";
    const fields = [...(scroller ?? frame).querySelectorAll(FIELD)].filter(sized);
    // At the end, the last field the footer could cover: one scrolled
    // wholly above the body's view has content after it (Rules and MCP
    // servers' choices, then a diff and the server rows, AJ-E3619 rank 24),
    // and isn't under the footer. A field cut at the view's foot still fails.
    const viewTop = scroller ? scroller.getBoundingClientRect().top + scroller.clientTop : -Infinity;
    const lastField = fields.filter((field) => field.getBoundingClientRect().bottom > viewTop + 0.5).at(-1);
    const labelled = root.getAttribute("aria-labelledby");
    const title = (labelled && document.getElementById(labelled)) || frame.querySelector("h1, h2, h3");
    for (const [name, el] of [
      ["title", title],
      ["close", frame.querySelector("[aria-label='Close']")],
      [at === "open" ? "first field" : "last field", at === "open" ? fields[0] : at === "end" ? lastField : null],
    ] as const) {
      const why = whole(el);
      if (why) problems.push(`reach: ${at}: ${name} ${why}`);
    }
    const rect = (el: Element | undefined) => (el ? (({ top, bottom, left, right }) => ({ top: Math.round(top), bottom: Math.round(bottom), left: Math.round(left), right: Math.round(right) }))(el.getBoundingClientRect()) : null);
    return {
      problems,
      facts: {
        dialog: rect(frame),
        header: rect(header[0]),
        body: scroller ? { ...rect(scroller), scrollHeight: scroller.scrollHeight, clientHeight: scroller.clientHeight, scrollTop: Math.round(scroller.scrollTop) } : null,
        footer: rect(footer[0]),
        primaries,
      },
    };
  }, where);
}

/** The body to its end (`1`) or its middle (`0.5`), then a frame. */
async function scrollBody(dialog: Locator, to: number): Promise<void> {
  await dialog.evaluate((root, share) => {
    const body = root.querySelector<HTMLElement>("[data-dialog-part='body']");
    if (body) body.scrollTop = Math.round((body.scrollHeight - body.clientHeight) * share);
  }, to);
  await dialog.page().evaluate(() => new Promise<void>((done) => requestAnimationFrame(() => requestAnimationFrame(() => done()))));
}

const OUT = resolve(process.cwd(), "../docs/qa/evidence/design-system");
const results: Record<string, unknown>[] = [];

for (const theme of ["dark", "light"] as const) {
  for (const size of SIZES) {
    for (const sheet of CASES) {
      const name = `${sheet.name} — ${size.width}x${size.height} — ${theme}`;
      test(`${name}: fixed header and footer, the body alone scrolls`, async ({ page }) => {
        await openDialogCase(page, theme, size, sheet);
        const dialog = topDialog(page);
        await expect(dialog).toBeVisible();
        // The dialog as it is, not a part's loading placeholder (lib/lazy's
        // `data-loading-parts`, as the gallery waits for it): Prices and
        // details was measured as an empty 24 px body while its table's
        // code loaded, and on CI the table arrived between two measures,
        // so the centred sheet grew and its header moved.
        await page.locator("html:not([data-loading-parts])").waitFor({ state: "attached" });
        await dialog.evaluate(() => new Promise<void>((done) => requestAnimationFrame(() => requestAnimationFrame(() => done()))));
        const opened = await measure(dialog, "open");
        await scrollBody(dialog, 1);
        const end = await measure(dialog, "end");
        await scrollBody(dialog, 0.5);
        const middle = await measure(dialog, "middle");
        const moved: string[] = [];
        for (const part of ["header", "footer"] as const) {
          const a = opened.facts[part] as Record<string, number> | null;
          for (const [at, other] of [["end", end], ["middle", middle]] as const) {
            const b = other.facts[part] as Record<string, number> | null;
            if (a && b && (Math.abs(a.top! - b.top!) > 1 || Math.abs(a.bottom! - b.bottom!) > 1)) moved.push(`4: the ${part} moved at the ${at} (${a.top}…${a.bottom} → ${b.top}…${b.bottom})`);
          }
        }
        const problems = [...opened.problems, ...end.problems.filter((p) => !p.startsWith("reach: end: first")), ...middle.problems.filter((p) => !p.startsWith("reach:")), ...moved];
        results.push({ dialog: sheet.name, size: `${size.width}x${size.height}`, theme, pass: problems.length === 0, problems, open: opened.facts, end: end.facts });
        expect(problems).toEqual([]);
      });
    }
  }
}

// Each worker (the gate runs it fully parallel, in shards) merges its
// rows into the one table, by dialog, size and theme.
test.afterAll(() => {
  if (results.length === 0) return;
  mkdirSync(OUT, { recursive: true });
  const file = resolve(OUT, "dialog-fit.json");
  const key = (r: Record<string, unknown>) => `${r.dialog}|${r.size}|${r.theme}`;
  let earlier: Record<string, unknown>[] = [];
  try {
    earlier = (JSON.parse(readFileSync(file, "utf8")) as { dialogs: Record<string, unknown>[] }).dialogs;
  } catch {
    earlier = [];
  }
  const mine = new Set(results.map(key));
  const known = new Set(CASES.map((sheet) => sheet.name));
  const rows = [...earlier.filter((r) => !mine.has(key(r)) && known.has(r.dialog as string)), ...results].sort((a, b) => key(a).localeCompare(key(b)));
  writeFileSync(file, JSON.stringify({ check: "VALIDATION N1 (ui/tests/visual/dialog-fit.spec.ts)", dialogs: rows }, null, 2) + "\n");
});
