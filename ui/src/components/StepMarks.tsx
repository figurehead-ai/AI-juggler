/**
 * The step marks for a flow of two or three steps (WIZ-1, DESIGN-SYSTEM
 * §4.3), in its header. AJ-E3618 (D-126): promoted from the switch
 * dialog's frame to the shared kit, so Add a fresh app's "1 Name it —
 * 2 Sign in" and the switch's three steps are one piece. A flow of four or
 * more takes `FlowSteps` beside the form instead.
 */
import type { JSX } from "react";
import { IconCheck } from "./icons-controls";

/** The step marks (WIZ-1, DESIGN-SYSTEM §4.3): "Step 2 of 3: What's
 * carried" for screen readers, then each step as a numbered dot and its name,
 * joined: the ones done ticked on the accent's tint, the current one filled
 * in the accent and marked `aria-current`, the rest a quiet ring. Only the
 * steps that render are listed (§8). */
export function StepMarks({ steps, step, testId, label }: { steps: readonly string[]; step: number; testId: string; label?: string }): JSX.Element {
  return (
    <div className="flex flex-col gap-2" data-kit="step-marks" data-testid={testId} aria-live="polite">
      {/* Said to screen readers only: the stepper below shows it (D-142 B3:
          capitals only over groups, never a second heading). */}
      <p className="sr-only">
        Step {step + 1} of {steps.length}: {steps[step]}
      </p>
      <ol aria-label={label} className="flex flex-wrap items-center gap-x-2 gap-y-1.5">
        {steps.map((title, index) => {
          const done = index < step;
          const now = index === step;
          return (
            <li key={title} aria-current={now ? "step" : undefined} data-done={done ? "true" : undefined} className="flex items-center gap-2">
              {index > 0 && <span aria-hidden="true" className={"h-px w-5 " + (done || now ? "bg-accent/60" : "bg-hairline")} />}
              <span
                aria-hidden="true"
                className={
                  "flex size-5 shrink-0 items-center justify-center rounded-full text-label font-semibold tabular-nums " +
                  (now ? "bg-accent-fill text-white" : done ? "bg-accent-soft text-accent-hi" : "text-muted inset-ring-[1.5px] inset-ring-faint/70")
                }
              >
                {done ? <IconCheck width={12} height={12} strokeWidth={3} /> : index + 1}
              </span>
              {done && <span className="sr-only">Done: </span>}
              <span className={"text-meta " + (now ? "font-semibold text-ink" : done ? "text-ink-2" : "text-muted")}>{title}</span>
            </li>
          );
        })}
      </ol>
    </div>
  );
}
