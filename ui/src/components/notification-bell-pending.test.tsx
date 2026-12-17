/**
 * 0.5.10: the centre is lazily loaded. A click before its code arrived
 * opened it once it had, even after an Escape meant to close it (and over
 * what had opened since, inert under it: the cursor spec's legend). The
 * bell hears that Escape while the code is on the way.
 */
import { act, cleanup, fireEvent, render, screen } from "@testing-library/react";
import { afterEach, expect, it, vi } from "vitest";

const code = vi.hoisted(() => {
  let arrive: () => void = () => {};
  const here = new Promise<void>((resolve) => {
    arrive = resolve;
  });
  return { here, arrive: () => arrive() };
});

vi.mock("./NotificationCentre", async () => {
  await code.here;
  return { NotificationCentre: () => <div data-testid="notification-centre" /> };
});

afterEach(cleanup);

it("an Escape while the centre's code is on the way cancels the open", async () => {
  const { NotificationBell } = await import("./NotificationBell");
  const { useCentreOpen } = await import("../lib/notices-store");
  function Open() {
    return <span data-testid="open">{String(useCentreOpen())}</span>;
  }
  render(
    <>
      <NotificationBell sessions={[]} />
      <Open />
    </>,
  );
  fireEvent.click(screen.getByTestId("notification-bell"));
  expect(screen.getByTestId("open").textContent).toBe("true");
  expect(screen.queryByTestId("notification-centre")).toBeNull();
  fireEvent.keyDown(window, { key: "Escape" });
  expect(screen.getByTestId("open").textContent).toBe("false");
  await act(async () => {
    code.arrive();
    await code.here;
    await new Promise((resolve) => setTimeout(resolve, 0));
  });
  expect(screen.queryByTestId("notification-centre")).toBeNull();
  // Once its code is here, the bell opens it at once.
  fireEvent.click(screen.getByTestId("notification-bell"));
  expect(await screen.findByTestId("notification-centre")).toBeTruthy();
});
