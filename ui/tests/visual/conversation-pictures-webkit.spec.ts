/**
 * 0.5.7 (item 1e): pictures in a conversation keep their width in WebKit,
 * the engine of the app's window (WKWebView). A picture sized
 * `min(100%, W)` inside your turn, whose width comes from what it holds,
 * gave WebKit nothing to size it from when it was the turn's ONE picture:
 * a 2 px line 160 px tall, loaded but unseen (two pictures in a row drew
 * whole, so it looked intermittent; Chromium, the gallery's engine, drew
 * every case whole). Measured here in WebKit, each case once its picture
 * is drawn: your words and one picture, one picture alone, a portrait
 * one, two in a row, one that arrives while the view is live, and a
 * tool's picture in the reply.
 */
import { expect, test, type Page } from "@playwright/test";
import { FIXTURE, open, picturesDrawn, session } from "./typed-conversation-page";

test.use({ browserName: "webkit", launchOptions: {} });

const picture = (line: number, nth: number, width = 1440, height = 900) => ({ kind: "image", image: { line, nth, media_type: "image/png", width, height, kind: "inline", url: null } });
const words = { kind: "text", text: "The checkout total is off by a cent. Here's what I see:" };

/** The fixture with your turn holding `blocks`. */
function yourTurn(blocks: unknown[]): typeof FIXTURE {
  const shown = FIXTURE.last_messages["typed-1"];
  const turns = shown.turns.map((turn, index) => (index === 0 ? { ...turn, blocks } : turn));
  return { ...FIXTURE, last_messages: { "typed-1": { ...shown, turns } } } as typeof FIXTURE;
}

/** The widths of your last turn's pictures once each is drawn. */
async function yourPictures(page: Page, count: number): Promise<number[]> {
  const thumbs = page.locator("[data-testid='last-turn'][data-speaker='you']").last().locator("[data-testid='conversation-image']");
  await expect(thumbs).toHaveCount(count);
  for (let nth = 0; nth < count; nth += 1) await expect(thumbs.nth(nth)).toHaveAttribute("data-state", "shown");
  return thumbs.evaluateAll((all) => all.map((one) => one.getBoundingClientRect().width));
}

const CASES: Array<[string, unknown[], number[]]> = [
  ["your words and one picture", [words, picture(1200, 0)], [256]],
  ["one picture alone", [picture(1200, 0)], [256]],
  ["a portrait picture", [words, picture(1200, 0, 700, 800)], [140]],
  ["two pictures in a row", [words, picture(1200, 0), picture(1200, 1)], [256, 256]],
];

for (const [name, blocks, widths] of CASES) {
  test(`${name}: drawn at its width`, async ({ page }) => {
    await open(page, "dark", 1280, yourTurn(blocks));
    await page.getByTestId("last-messages-scroll").evaluate((box) => (box.scrollTop = 0));
    expect(await yourPictures(page, widths.length)).toEqual(widths);
  });
}

test("one picture that arrives while the view is live: drawn at its width", async ({ page }) => {
  await open(page, "dark", 1280);
  await page.getByTestId("last-messages-scroll").evaluate((box) => (box.scrollTop = box.scrollHeight));
  await page.evaluate(
    ({ id, blocks }) => window.dispatchEvent(new CustomEvent("aij:preview-feed", { detail: { conversationId: id, turns: [{ speaker: "you", blocks }] } })),
    { id: session.id, blocks: [words, picture(9000, 0)] },
  );
  expect(await yourPictures(page, 1)).toEqual([256]);
});

for (const width of [1280, 1024]) {
  test(`your picture and a tool's picture keep their width — ${width}`, async ({ page }) => {
    await open(page, "dark", width);
    await picturesDrawn(page);
    for (const speaker of ["you", "assistant"]) {
      const thumb = page.locator(`[data-testid='last-turn'][data-speaker='${speaker}'] [data-testid='conversation-image']`).first();
      await thumb.scrollIntoViewIfNeeded();
      const box = await thumb.boundingBox();
      expect(box?.width ?? 0, `${speaker}'s picture at ${width}`).toBeGreaterThan(100);
    }
  });
}
