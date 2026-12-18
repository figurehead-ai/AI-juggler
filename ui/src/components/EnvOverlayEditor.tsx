import { useEffect, useId, useState, type JSX } from "react";
import { Button } from "./primitives";
import { IconClose } from "./icons-controls";
import { IconPlus } from "./icons-actions";
import { errorText } from "../lib/bridge";
import { launchRecipeEnvGet, launchRecipeEnvSet } from "../lib/ipc/expert";
import { Bone } from "./skeleton";

/**
 * AJ-E309 Req.5: the environment-override editor for one Launch
 * settings — extra variables injected when an Instance starts. The
 * backend is the authority (it refuses isolation keys and
 * credential-shaped names with a coded error); the same rules run
 * here first so the user sees the reason inline, before Save.
 */

const CREDENTIAL_SEGMENTS = new Set([
  "KEY",
  "APIKEY",
  "TOKEN",
  "SECRET",
  "PASSWORD",
  "PASSWD",
  "CREDENTIAL",
  "CREDENTIALS",
  "AUTH",
  "OAUTH",
  "BEARER",
  "COOKIE",
]);

/** The inline reason a row would be refused, or null when it's fine
 * (mirrors `validate_env_overlay` in the app crate). */
export function envRowProblem(key: string, value: string, protectedKeys: string[]): string | null {
  if (key.length === 0) return value.length > 0 ? "Name the variable" : null;
  if (!/^[A-Z_][A-Z0-9_]{0,63}$/.test(key)) return "Use capitals, digits and _ (e.g. MY_FLAG)";
  if (protectedKeys.includes(key)) return "Managed by AI Juggler — it keeps this app isolated";
  if (key.split("_").some((segment) => CREDENTIAL_SEGMENTS.has(segment))) {
    return "Looks like a credential — sign in with the app's own sign-in instead";
  }
  if (value.length > 1024 || /[\0\n\r]/.test(value)) return "One line, under 1 KB";
  return null;
}

type Row = { key: string; value: string };

export function EnvOverlayEditor({
  recipeId,
  protectedKeys,
  onSaved,
}: {
  recipeId: string;
  protectedKeys: string[];
  onSaved?: (env: Record<string, string>) => void;
}): JSX.Element {
  const base = useId();
  const [rows, setRows] = useState<Row[] | null>(null);
  const [saved, setSaved] = useState<Row[]>([]);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [notice, setNotice] = useState<string | null>(null);

  useEffect(() => {
    let alive = true;
    setRows(null);
    setError(null);
    setNotice(null);
    void launchRecipeEnvGet(recipeId)
      .then((env) => {
        if (!alive) return;
        const loaded = Object.entries(env).map(([key, value]) => ({ key, value }));
        setRows(loaded);
        setSaved(loaded);
      })
      .catch((cause) => {
        if (alive) {
          setRows([]);
          setError(errorText(cause));
        }
      });
    return () => {
      alive = false;
    };
  }, [recipeId]);

  if (rows === null) {
    // Its rows as they land: a name and a value field each.
    return (
      <div className="flex flex-col gap-2" aria-busy="true" data-testid="env-overlay-loading">
        <span className="sr-only">Loading environment overrides</span>
        {[0, 1].map((row) => (
          <span key={row} aria-hidden="true" className="flex items-center gap-2">
            <Bone className="h-8 w-40 shrink-0 rounded-lg" />
            <Bone className="h-8 flex-1 rounded-lg" />
          </span>
        ))}
      </div>
    );
  }

  const problems = rows.map((row) => envRowProblem(row.key, row.value, protectedKeys));
  const filled = rows.filter((row) => row.key.length > 0);
  const duplicate = filled.find(
    (row, index) => filled.findIndex((other) => other.key === row.key) !== index,
  );
  const dirty = JSON.stringify(filled) !== JSON.stringify(saved);
  const blocked = problems.some((problem) => problem !== null) || duplicate !== undefined;

  const save = async () => {
    setBusy(true);
    setError(null);
    setNotice(null);
    try {
      const env = Object.fromEntries(filled.map((row) => [row.key, row.value]));
      const stored = await launchRecipeEnvSet(recipeId, env);
      const next = Object.entries(stored).map(([key, value]) => ({ key, value }));
      setRows(next);
      setSaved(next);
      setNotice("Saved — applies the next time this app starts.");
      onSaved?.(stored);
    } catch (cause) {
      setError(errorText(cause));
    } finally {
      setBusy(false);
    }
  };

  // AJ-E3619 (D-126 batch 1, rank 8): the kit's field look (filled, a
  // near-invisible edge), the column names said once above the rows, a
  // quiet × per row, and the foot: Add variable as a text action, then
  // why Save waits, then Save (secondary: the page keeps its one primary).
  const field = "h-9 min-w-0 rounded-[10px] bg-control px-3 font-mono text-meta text-ink outline-none inset-ring-1 inset-ring-frame placeholder:text-faint focus:inset-ring-focus focus:ring-4 focus:ring-accent-soft";
  return (
    <div className="flex flex-col gap-2" data-testid="env-overlay-editor">
      {rows.length === 0 ? (
        <p className="text-meta text-muted">None yet: the defaults apply.</p>
      ) : (
        <>
          <div aria-hidden="true" className="grid grid-cols-[minmax(0,2fr)_minmax(0,1fr)_28px] gap-2 text-label text-muted">
            <span>Name</span>
            <span>Value</span>
          </div>
          <ul className="flex flex-col gap-2">
            {rows.map((row, index) => {
              const problem = problems[index];
              const problemId = `${base}-problem-${index}`;
              return (
                <li key={index} className="flex flex-col gap-1" data-testid="env-row">
                  <div className="grid grid-cols-[minmax(0,2fr)_minmax(0,1fr)_28px] items-center gap-2">
                    <input autoCorrect="off" autoCapitalize="off"
                      value={row.key}
                      aria-label={`Variable name ${index + 1}`}
                      aria-invalid={problem !== null}
                      aria-describedby={problem !== null ? problemId : undefined}
                      placeholder="NAME"
                      spellCheck={false}
                      onChange={(event) =>
                        setRows((current) =>
                          (current ?? []).map((entry, at) =>
                            at === index ? { ...entry, key: event.target.value.toUpperCase() } : entry,
                          ),
                        )
                      }
                      className={field}
                      data-testid="env-key"
                    />
                    <input autoCorrect="off" autoCapitalize="off"
                      value={row.value}
                      aria-label={`Value for ${row.key || `variable ${index + 1}`}`}
                      placeholder="value"
                      spellCheck={false}
                      onChange={(event) =>
                        setRows((current) =>
                          (current ?? []).map((entry, at) =>
                            at === index ? { ...entry, value: event.target.value } : entry,
                          ),
                        )
                      }
                      className={field}
                      data-testid="env-value"
                    />
                    <button
                      type="button"
                      aria-label={`Remove ${row.key || `variable ${index + 1}`}`}
                      title="Remove"
                      onClick={() => setRows((current) => (current ?? []).filter((_, at) => at !== index))}
                      className="flex size-7 items-center justify-center rounded-md text-muted hover:bg-hover hover:text-ink"
                    >
                      <IconClose width={14} height={14} />
                    </button>
                  </div>
                  {problem !== null && (
                    <span id={problemId} className="text-meta text-danger" data-testid="env-problem">
                      {problem}
                    </span>
                  )}
                </li>
              );
            })}
          </ul>
        </>
      )}
      {duplicate !== undefined && (
        <p className="text-meta text-danger">{duplicate.key} is listed twice.</p>
      )}
      <div className="flex flex-wrap items-center gap-3 pt-1">
        <button
          type="button"
          className="flex items-center gap-1 text-meta text-accent-hi hover:underline"
          onClick={() => setRows((current) => [...(current ?? []), { key: "", value: "" }])}
          data-testid="env-add"
        >
          <IconPlus width={14} height={14} />
          Add variable
        </button>
        <span className="flex-1" />
        <span className="text-meta text-muted" role="status">
          {notice ?? (dirty ? "Applies the next time it starts" : "No changes yet")}
        </span>
        <Button
          size="sm"
          variant="secondary"
          disabled={!dirty || blocked || busy}
          onClick={() => void save()}
          data-testid="env-save"
        >
          {busy ? "Saving…" : "Save"}
        </Button>
      </div>
      {error && (
        <p className="text-meta text-danger" role="alert" data-testid="env-error">
          {error}
        </p>
      )}
    </div>
  );
}
