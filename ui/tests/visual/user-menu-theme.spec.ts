/**
 * H23 (the 0.5.3 SU1 walk): an accessibility press on your menu's Light
 * seemed not to switch the theme, where Settings › General › Light did.
 * In WebKit, as the app runs. An AXPress (VoiceOver's) reaches a web
 * button as WebKit's simulated click: focus, then mousedown, mouseup and
 * click with no pointer events (measured in a WKWebView on the preview
 * build, AXPress on the menu's Light: dark → light, the menu left open).
 * These keep that press and the keyboard's Return and Space working.
 */
import { expect, test, type Page } from "@playwright/test";

test.use({ browserName: "webkit", launchOptions: {} });

async function openMenu(page: Page) {
  await page.addInitScript(() => {
    localStorage.setItem("aij.onboarding.dismissed", "1");
    sessionStorage.setItem("aij.ready.skipped", "1");
    if (!sessionStorage.getItem("h23.seeded")) {
      localStorage.setItem("aij.theme", "dark");
      sessionStorage.setItem("h23.seeded", "1");
    }
  });
  await page.emulateMedia({ reducedMotion: "reduce", colorScheme: "dark" });
  await page.setViewportSize({ width: 1280, height: 800 });
  await page.goto("/");
  await page.getByTestId("user-menu-button").click();
  const group = page.getByRole("menu", { name: "Your menu" }).getByRole("group", { name: "Appearance" });
  await expect(group).toBeVisible();
  return (label: string) => group.getByRole("menuitemradio", { name: label });
}

const theme = (page: Page) => page.evaluate(() => [document.documentElement.dataset.theme, localStorage.getItem("aij.theme")]);

test("an accessibility press on your menu's Light switches the theme and leaves the menu open", async ({ page }) => {
  const choice = await openMenu(page);
  // What WebKit's AXPress sends: focus, then mouse events with no pointer events.
  await choice("Light").evaluate((button) => {
    (button as HTMLButtonElement).focus();
    for (const type of ["mousedown", "mouseup", "click"]) button.dispatchEvent(new MouseEvent(type, { bubbles: true, cancelable: true, view: window }));
  });
  expect(await theme(page)).toEqual(["light", "light"]);
  await expect(choice("Light")).toHaveAttribute("aria-checked", "true");
  await expect(page.getByRole("menu", { name: "Your menu" })).toBeVisible();
});

test("Return and Space on your menu's theme choices switch it", async ({ page }) => {
  const choice = await openMenu(page);
  await choice("Light").focus();
  await page.keyboard.press("Enter");
  expect(await theme(page)).toEqual(["light", "light"]);
  await choice("Dark").focus();
  await page.keyboard.press("Space");
  expect(await theme(page)).toEqual(["dark", "dark"]);
  await expect(choice("Dark")).toHaveAttribute("aria-checked", "true");
});
