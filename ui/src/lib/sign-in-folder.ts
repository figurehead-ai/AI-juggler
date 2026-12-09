/**
 * D-181 — signing a folder's CLI in again from anywhere that finds its
 * sign-in ended (the limits probe's "its own sign-in here has ended"): the
 * shell opens the folder's sign-in terminal, as Home's Sign in does.
 */

/** The event the shell listens for. */
export const SIGN_IN_FOLDER = "aij:sign-in-folder";

/** What the event carries: the folder (an account id) and its name. */
export interface SignInFolder {
  id: string;
  label: string;
}

/** Opens folder `id`'s sign-in terminal (titled with `label`). */
export function signInFolder(id: string, label: string): void {
  window.dispatchEvent(new CustomEvent<SignInFolder>(SIGN_IN_FOLDER, { detail: { id, label } }));
}
