/**
 * The skeleton kit's shapes (the standing loading rule, 2026-12-18:
 * "every panel that can take time to load" shows a designed skeleton
 * shaped like its real content, never a bare "—" or a lone "Loading…").
 *
 * A bone is the skeleton tone with the shared shimmer (styles.css
 * `.skeleton-bone`: one soft light sweeping across every bone on screen,
 * still under reduced motion). Each shape here stands in for one real
 * thing at its real size: a text line is as tall as its line of type, a
 * number as tall as a stat figure, so nothing moves when the content
 * lands. Bones are decoration (`aria-hidden`): the region that holds
 * them (`SkeletonRegion`, `LoadingState`) says what is loading.
 */
import { useState, type CSSProperties, type JSX } from "react";

/** The sweep's length (styles.css `.skeleton-bone`), ms. */
const SWEEP_MS = 1_800;

/** Where the window's clock is in the sweep now: a bone starts that far
 * in, so bones drawn at different moments still sweep as one. */
function sweepPhase(): string {
  const now = typeof performance === "undefined" ? 0 : performance.now();
  return `${-Math.round(now % SWEEP_MS)}ms`;
}

const DISPLAY = /(^|\s)(hidden|flex|inline-block|inline-flex|grid|inline)(\s|$)/;

/** One bone: its size, corners and any layout in `className`. */
export function Bone({ className = "", style, testId }: { className?: string; style?: CSSProperties; testId?: string }): JSX.Element {
  // Fixed at its first draw: a re-render never moves its light.
  const [delay] = useState(sweepPhase);
  // A span drawn as a block, unless its class sets its own display.
  const display = DISPLAY.test(className) ? "" : "block ";
  return <span aria-hidden="true" className={`skeleton-bone ${display}${className}`} style={{ animationDelay: delay, ...style }} data-bone="" data-testid={testId} />;
}

/** A bar with the kit's small corners (its size in `className`). */
export function Bar({ className, style }: { className: string; style?: CSSProperties }): JSX.Element {
  return <Bone className={`rounded ${className}`} style={style} />;
}

/** The type styles a text line can stand in for. */
export type TextSize = "label" | "meta" | "body" | "section" | "title" | "stat";

/** A line of each type's bar: about its x-height, so it reads as text. */
const TEXT_BAR: Record<TextSize, string> = {
  label: "h-2",
  meta: "h-2.5",
  body: "h-3",
  section: "h-3.5",
  title: "h-5",
  stat: "h-7 rounded-md",
};

/** A text line's box (`1lh` of its type), so a placeholder line is as
 * tall as the line it stands in for. `text` is the type's class. */
export function Line({ text, className }: { text: string; className: string }): JSX.Element {
  return (
    <span aria-hidden="true" className={`flex h-[1lh] items-center ${text}`}>
      <Bar className={className} />
    </span>
  );
}

/** A line of text in a type style, `width` its Tailwind width ("w-2/3"). */
export function TextBone({ size = "body", width = "w-2/3", className = "" }: { size?: TextSize; width?: string; className?: string }): JSX.Element {
  return <Line text={`text-${size} ${className}`} className={`${TEXT_BAR[size]} ${width}`} />;
}

/** A few lines of a paragraph: full lines, the last one shorter. */
export function TextLines({ lines = 2, size = "body", last = "w-3/5" }: { lines?: number; size?: TextSize; last?: string }): JSX.Element {
  return (
    <span aria-hidden="true" className="flex flex-col">
      {Array.from({ length: lines }, (_, index) => (
        <TextBone key={index} size={size} width={index === lines - 1 ? last : index % 2 === 0 ? "w-full" : "w-11/12"} />
      ))}
    </span>
  );
}

/** A big figure (a stat tile's number): a stat line's height. */
export function NumberBone({ width = "w-24" }: { width?: string }): JSX.Element {
  return <TextBone size="stat" width={width} />;
}

/** A pill: a chip, a badge, a small button. */
export function Pill({ width = "w-16", height = "h-5" }: { width?: string; height?: string }): JSX.Element {
  return <Bone className={`shrink-0 rounded-full ${height} ${width}`} />;
}

/** A button's shape (its usual 28 px height). */
export function ButtonBone({ width = "w-24" }: { width?: string }): JSX.Element {
  return <Bone className={`h-7 shrink-0 rounded-lg ${width}`} />;
}

/** A status dot or a legend swatch. */
export function Dot({ size = "size-2.5", square = false }: { size?: string; square?: boolean }): JSX.Element {
  return <Bone className={`shrink-0 ${size} ${square ? "rounded-[3px]" : "rounded-full"}`} />;
}

/** An app icon or avatar's tile. */
export function IconBone({ size = "size-5", round = false }: { size?: string; round?: boolean }): JSX.Element {
  return <Bone className={`shrink-0 ${size} ${round ? "rounded-full" : "rounded-md"}`} />;
}
