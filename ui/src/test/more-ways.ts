/**
 * AJ-E3619 (rank 5): the found step's other ways in are one menu, "Other
 * ways to add". In a test, as a user does: open it, then click the line.
 * Not inside an `act` (its update would wait for the act to end).
 */
import { fireEvent, screen } from "@testing-library/react";

/** Opens Other ways to add and clicks the line named `name`. */
export function moreWay(name: "Set up a new app instead" | "Add an app" | "Add from another folder…" | "Look again"): void {
  fireEvent.click(screen.getByTestId("first-run-more-ways"));
  fireEvent.click(screen.getByRole("menuitem", { name }));
}
