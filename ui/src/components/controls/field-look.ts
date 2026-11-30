/**
 * D-126, AJ-E1550 — the kit's one field look (DateField, TimeField):
 * filled (the control tone), a near-invisible edge, 10 px corners; while
 * it's typed in, the focus edge and a soft halo; a field whose words
 * can't be read, a danger edge.
 */
/** A one-line text field in the kit's look (FRM-10): the control fill,
 * the frame's edge, the accent's focus ring. */
export const FIELD_INPUT = "h-9 rounded-[10px] bg-control px-3 text-body text-ink outline-none inset-ring-1 inset-ring-frame focus:inset-ring-focus focus:ring-4 focus:ring-accent-soft";

export const FIELD_SHELL = "inline-flex items-center rounded-[10px] bg-control text-ink inset-ring-1 focus-within:inset-ring-[1.5px] focus-within:ring-4 focus-within:ring-accent-soft";

/** The field's edge: hairline, or danger when its words can't be read. */
export function fieldEdge(error: boolean): string {
  return error ? "inset-ring-danger/70 focus-within:inset-ring-danger" : "inset-ring-frame focus-within:inset-ring-focus";
}
