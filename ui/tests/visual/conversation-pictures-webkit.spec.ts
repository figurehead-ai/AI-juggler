/**
 * 0.5.7 (item 1e): pictures in a conversation keep their width in WebKit,
 * the engine of the app's window (WKWebView). A picture sized
 * `min(100%, W)` inside your turn, whose width comes from what it holds,
 * gave WebKit nothing to size it from: it drew a 1 px line 160 px tall
 * (Chromium, the gallery's engine, drew it whole). Here each picture, a
 * pasted one in your turn and a tool's in the reply, is wider than 100 px
 * at 1280 and 1024, measured in WebKit.
 */
import { expect, test } from "@playwright/test";
import { open, picturesDrawn } from "./typed-conversation-page";

test.use({ browserName: "webkit", launchOptions: {} });

for (const width of [1280, 1024]) {
  test(`a pasted picture and a tool's picture keep their width — ${width}`, async ({ page }) => {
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
