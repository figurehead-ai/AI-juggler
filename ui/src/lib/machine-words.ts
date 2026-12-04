/**
 * This machine's name on screen, in one place (the OS seam, D-52): "This
 * Mac" on macOS; the Windows and Linux releases name theirs here.
 */
export const THIS_MACHINE = "This Mac";

/** The same, inside a sentence ("No sessions on this Mac yet"): from the
 * one name above, so each OS sets it once. */
export const THIS_MACHINE_IN_TEXT = THIS_MACHINE.replace(/^This\b/, "this");

/** One machine, as a kind of page (a page's label above its name). */
export const MACHINE_WORD = THIS_MACHINE.replace(/^This\s+/, "");

/** Several machines ("Macs"), from the one word above. */
export const MACHINES_WORD = `${MACHINE_WORD}s`;

/** The system's own name ("Built into macOS", Apple's on-device model):
 * from here, so each OS sets it once (AJ-E3812). */
export const SYSTEM_NAME = "macOS";

/** The system's own model, by one name everywhere: the name the built-in
 * model list gives it (`builtin.json`, which the engine's display name and
 * every summary's, review's and Bot answer's model name come from), for
 * the words written here (`scripts/testing_provenance_lint.py` holds them
 * equal). */
export const SYSTEM_MODEL = "Apple's on-device model";

/** The same where room is short: Bot's header (the engine's `short_name`,
 * `models/mod.rs`) and the preview's engine. */
export const SYSTEM_MODEL_SHORT = "Apple on-device";
