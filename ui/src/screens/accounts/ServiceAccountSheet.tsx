/**
 * AJ-E1601 (D-34) — Add account › More › Through another service. A
 * subscription that runs Claude Code or Codex for you (OpenCode Go, Kimi)
 * becomes an account with a profile per tool, each in its own folder AI
 * Juggler makes and points at the service's published address.
 *
 * The key is pasted once into a masked field and goes straight to the
 * macOS Keychain; it is never shown again, never kept here once added,
 * and only that account's sessions are started with it.
 */
import { useEffect, useMemo, useState, type JSX } from "react";
import { Button } from "../../components/primitives";
import { UsageChip } from "./ServiceParts";
import { listWords } from "../../lib/account-terms";
import { FIELD_INPUT } from "../../components/controls/field-look";
import { Modal } from "../../components/form";
// AJ-E3619 rank 23 (D-126 batch 4): the kit pieces of the key step.
import { ToolLogo } from "../../components/ToolLogo";
import { Alert } from "../../components/Alert";
import { Section } from "../../components/Section";
import { Fact, FactPanel } from "../../components/FactPanel";
import { CheckCard, Disclosure, Segmented } from "../../components/controls";
import { IconKey, IconPlus } from "../../components/icons-actions";
import { IconGauge, IconLock } from "../../components/bot/bot-icons";
import { accountsList } from "../../lib/ipc/accounts";
import { errorText } from "../../lib/bridge";
import { providersDiscover } from "../../lib/ipc/providers";
import type { AccountInfo } from "../../types/generated/AccountInfo";
import { providerDisplayName, toolFound } from "../../lib/providers";
import { toolSpec } from "../../lib/tools";
import { serviceAccountAdd, servicesList, type ServiceInfo } from "../../lib/ipc/services";
import { freeLabel } from "../FreshAccountStep";
import { Picker } from "../../components/controls";
import { IconConnect } from "../../components/icons-menu";
import { Bone, IconBone, TextBone } from "../../components/skeleton";

/** A tool's row: on or off, its model and its name (`null`: the default). */
type Pick = { on: boolean; model: string | null; label: string | null };

export function ServiceAccountSheet({
  serviceId,
  onClose,
  onAdded,
}: {
  serviceId: string;
  onClose: () => void;
  /** The account was added: its profiles. */
  onAdded: (profiles: AccountInfo[]) => void;
}): JSX.Element {
  const [service, setService] = useState<ServiceInfo | null>(null);
  const [taken, setTaken] = useState<string[]>([]);
  const [found, setFound] = useState<Set<string> | null>(null);
  const [plan, setPlan] = useState<string>("");
  const [key, setKey] = useState("");
  const [picks, setPicks] = useState<Record<string, Pick>>({});
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);
  // the refusal is about the key as it is now (cleared on change).
  const [stale, setStale] = useState(false);

  useEffect(() => {
    let alive = true;
    void servicesList().then((rows) => alive && setService(rows.find((row) => row.service.id === serviceId) ?? null));
    void accountsList().then((rows) => alive && setTaken(rows.map((row) => row.label)), () => undefined);
    void providersDiscover().then(
      (rows) => alive && setFound(new Set(rows.filter(toolFound).map((row) => row.provider))),
      () => alive && setFound(new Set()),
    );
    return () => {
      alive = false;
    };
  }, [serviceId]);

  // The first tool found on this Mac starts on; the rest wait for a click.
  useEffect(() => {
    if (!service || found === null) return;
    const first = service.tools.find((tool) => found.has(tool.tool)) ?? service.tools[0];
    setPicks(Object.fromEntries(service.tools.map((tool) => [tool.tool, { on: tool.tool === first?.tool, model: null, label: null }])));
    setPlan(service.plans[0] ?? "");
  }, [service, found]);

  // Default names: the service's short name ("Go"), then with the tool's.
  const names = useMemo(() => {
    const out: Record<string, string> = {};
    const used = [...taken];
    for (const tool of service?.tools ?? []) {
      const pick = picks[tool.tool];
      if (!pick?.on) continue;
      const short = service!.service.short_name;
      const base = Object.keys(out).length === 0 ? short : `${short} ${toolSpec(tool.tool).short_name}`;
      const name = pick.label ?? freeLabel(base, used);
      out[tool.tool] = name;
      used.push(name);
    }
    return out;
  }, [service, picks, taken]);

  if (!service) {
    return (
      <Modal icon={IconConnect} title="Through another service" onClose={onClose} testId="service-account-sheet">
        {/* The sheet as it lands: the service's squircle and words, the
            key's field, the tools to use it with (the standing loading rule). */}
        <div role="status" aria-label="Loading the service" aria-busy="true" className="flex flex-col gap-5" data-testid="service-account-loading">
          <span className="sr-only">Loading the service</span>
          <span className="flex items-center gap-3">
            <IconBone size="size-10" />
            <span className="flex min-w-0 flex-1 flex-col">
              <TextBone size="section" width="w-1/3" />
              <TextBone size="meta" width="w-1/2" />
            </span>
          </span>
          <span className="flex flex-col gap-1.5">
            <TextBone size="meta" width="w-20" />
            <Bone className="h-9 w-full rounded-lg" />
          </span>
          <span className="grid grid-cols-2 gap-2.5">
            {[0, 1].map((card) => (
              <span key={card} className="flex items-center gap-2.5 rounded-card bg-surface-2 p-3">
                <IconBone size="size-8" />
                <TextBone size="body" width="w-1/2" />
              </span>
            ))}
          </span>
        </div>
      </Modal>
    );
  }
  const chosen = service.tools.filter((tool) => picks[tool.tool]?.on);
  const modelOf = (tool: ServiceInfo["tools"][number]) => picks[tool.tool]?.model ?? tool.models[0] ?? "";
  const ready = key.trim().length > 0 && chosen.length > 0 && chosen.every((tool) => modelOf(tool).trim().length > 0 && names[tool.tool]?.trim());
  const set = (tool: string, change: Partial<Pick>) => setPicks((all) => ({ ...all, [tool]: { ...all[tool]!, ...change } }));

  const add = async () => {
    setBusy(true);
    setError(null);
    try {
      const profiles = await serviceAccountAdd({
        service: service.service.id,
        plan: plan || null,
        key,
        profiles: chosen.map((tool) => ({ tool: tool.tool, label: names[tool.tool]!.trim(), model: modelOf(tool).trim() })),
      });
      setKey("");
      onAdded(profiles);
    } catch (cause) {
      setError(errorText(cause));
      setStale(true);
      setBusy(false);
    }
  };

  // AJ-E3619 rank 23 (D-126 batch 4): the key step on the kit.
  // - Header: the service's letter squircle at 40, what it is and who runs it.
  // - Plan as a Segmented (2 to 4 plans), and only when there's a choice (D-127).
  // - The key in the kit's field look: label above (FRM-1), no placeholder
  //   standing in for it (FRM-2), one help line with the door to the
  //   service's key page (FRM-3), autocorrect off (FRM-8); a refusal is a
  //   broken Alert right under it, the field's edge red until it changes
  //   (FRM-5, ALR-1).
  // - "Use it with" as CheckCards (logo 32, ring, fill and check), then
  //   one row per chosen tool (logo 24): its model and its App name.
  // - A live "What happens" panel: where the key goes, the Apps it makes,
  //   how honest their usage can be, with the service's own words behind
  //   the one "What does this mean?".
  // - Foot: the Keychain line, Cancel the ghost, "Add <service>" the one primary.
  const refusal = error ? splitRefusal(error) : null;
  const made = chosen.map((tool) => `${names[tool.tool] ?? ""} (${providerDisplayName(tool.tool)})`);
  return (
    <Modal
      logo={<ToolLogo tool={service.service.id} name={service.service.name} size={40} />}
      title={`Add ${service.service.name}`}
      subtitle={`A subscription that answers for your tools · by ${service.vendor}`}
      onClose={onClose}
      wide
      testId="service-account-sheet"
      footer={
        <>
          <p className="mr-auto flex min-w-0 items-center gap-2 text-meta text-muted">
            <IconLock aria-hidden="true" width={14} height={14} className="shrink-0" />
            The key goes straight to the macOS Keychain.
          </p>
          <Button variant="ghost" onClick={onClose}>
            Cancel
          </Button>
          <Button variant="primary" disabled={!ready || busy} onClick={() => void add()} data-testid="service-add">
            {busy ? "Adding…" : `Add ${service.service.name}`}
          </Button>
        </>
      }
    >
      <div className="flex flex-col gap-5">
        {service.plans.length > 1 && (
          <div className="flex flex-col gap-1.5">
            <span className="text-meta font-medium text-ink" id="service-plan-label">
              Plan
            </span>
            {service.plans.length <= 4 ? (
              <Segmented label="Plan" value={plan} onChange={setPlan} segments={service.plans.map((name) => ({ value: name, label: name }))} testId="service-plan" className="self-start" />
            ) : (
              <Picker choice ariaLabel="Plan" value={plan} onChange={setPlan} testId="service-plan" className="self-start" options={service.plans.map((name) => ({ value: name, label: name }))} />
            )}
          </div>
        )}
        <div className="flex flex-col gap-1.5">
          <label htmlFor="service-key" className="text-meta font-medium text-ink">
            {service.service.key_name}
          </label>
          <input
            id="service-key"
            type="password"
            value={key}
            onChange={(event) => {
              setKey(event.target.value);
              setStale(false);
            }}
            autoComplete="off"
            autoCorrect="off"
            autoCapitalize="off"
            spellCheck={false}
            aria-invalid={refusal !== null && stale ? true : undefined}
            aria-describedby={refusal && stale ? "service-key-refused" : "service-key-help"}
            data-autofocus
            className={"h-10 rounded-[10px] bg-control px-3 text-body text-ink outline-none inset-ring-1 focus:ring-4 focus:ring-accent-soft " + (refusal && stale ? "inset-ring-danger/70 focus:inset-ring-danger" : "inset-ring-frame focus:inset-ring-focus")}
            data-testid="service-key"
          />
          {refusal && stale ? (
            <div id="service-key-refused">
              <Alert level="broken" live="alert" title={refusal.title} testId="service-error">
                {refusal.body}
              </Alert>
            </div>
          ) : (
            <span id="service-key-help" className="text-meta text-muted">
              Paste it once; it's never shown again.{" "}
              <a href={service.service.console_url} target="_blank" rel="noreferrer" className="rounded font-medium text-accent-hi outline-none underline-offset-2 hover:underline focus-visible:ring-2 focus-visible:ring-accent/60">
                Get one on {service.service.name}'s site ↗
              </a>
            </span>
          )}
        </div>
        <Section title="Use it with" help="Each becomes an App in AI Juggler" testId="service-tools">
          <div className="grid grid-cols-1 gap-2.5 @container sm:grid-cols-2">
            {service.tools.map((tool) => {
              const pick = picks[tool.tool];
              const here = found === null || found.has(tool.tool);
              return (
                <div key={tool.tool} className="flex min-w-0" data-testid="service-tool" data-tool={tool.tool}>
                  <CheckCard
                    checked={pick?.on ?? false}
                    onChange={(on) => set(tool.tool, { on })}
                    logo={<ToolLogo tool={tool.tool} kind="cli" size={32} />}
                    title={providerDisplayName(tool.tool)}
                    sub={here ? "Installed · CLI" : "Not on this Mac yet"}
                    testId="service-tool-on"
                  />
                </div>
              );
            })}
          </div>
          {chosen.length > 0 && (
            <div className="mt-1 flex flex-col gap-2" data-testid="service-tool-details">
              {chosen.map((tool) => (
                <div key={tool.tool} className="grid grid-cols-[24px_minmax(0,1fr)_minmax(0,1fr)] items-end gap-x-3 gap-y-1.5 rounded-card bg-surface-2 px-3.5 py-3" data-testid="service-tool-detail" data-tool={tool.tool}>
                  <span className="pb-2">
                    <ToolLogo tool={tool.tool} kind="cli" size={24} />
                  </span>
                  <div className="flex min-w-0 flex-col gap-1.5">
                    <span className="text-meta font-medium text-ink">Model</span>
                    {tool.models.length > 0 ? (
                      <Picker choice ariaLabel={`${providerDisplayName(tool.tool)}'s model`} value={modelOf(tool)} onChange={(model) => set(tool.tool, { model })} testId="service-model" options={tool.models.map((model) => ({ value: model, label: model }))} />
                    ) : (
                      <input
                        aria-label={`${providerDisplayName(tool.tool)}'s model`}
                        value={modelOf(tool)}
                        onChange={(event) => set(tool.tool, { model: event.target.value })}
                        autoCorrect="off"
                        autoCapitalize="off"
                        spellCheck={false}
                        className={FIELD_INPUT}
                        data-testid="service-model"
                      />
                    )}
                  </div>
                  <div className="flex min-w-0 flex-col gap-1.5">
                    <span className="text-meta font-medium text-ink">App name</span>
                    <input
                      aria-label={`${providerDisplayName(tool.tool)}'s App name`}
                      value={names[tool.tool] ?? ""}
                      onChange={(event) => set(tool.tool, { label: event.target.value })}
                      autoCorrect="off"
                      autoCapitalize="off"
                      spellCheck={false}
                      className={FIELD_INPUT}
                      data-testid="service-profile-name"
                    />
                  </div>
                  {tool.models.length === 0 && (
                    <span className="col-start-2 col-end-4 text-meta text-muted">
                      Type it as {service.service.name} names it.{" "}
                      <a href={tool.guide} target="_blank" rel="noreferrer" className="font-medium text-accent-hi underline-offset-2 hover:underline">
                        Its guide for {providerDisplayName(tool.tool)} ↗
                      </a>
                    </span>
                  )}
                </div>
              ))}
            </div>
          )}
        </Section>
        <FactPanel label="What happens" testId="service-what-happens">
          <Fact icon={IconKey} label="The key">
            Kept in the macOS Keychain; only {made.length > 0 ? listWords(chosen.map((tool) => names[tool.tool] ?? "")) : "its Apps"} {made.length === 1 ? "starts" : "start"} with it
          </Fact>
          <Fact icon={IconPlus} label="Makes">
            {made.length > 0 ? listWords(made) : "Nothing yet: pick a tool"}
          </Fact>
          <Fact icon={IconGauge} label="Usage">
            <span className="flex flex-wrap items-center gap-2" data-testid="service-usage">
              <UsageChip usage={service.service.usage} />
              {service.service.usage === "estimate" ? "Estimated from what their sessions use" : `Unknown here; ${service.service.name}'s own pages show it`}
            </span>
          </Fact>
        </FactPanel>
        <Disclosure summary="What does this mean?" testId="service-explain">
          <p className="mt-1.5 text-meta text-ink-2">{service.service.usage_words}</p>
        </Disclosure>
      </div>
    </Modal>
  );
}



/** a refusal's headline and its how-to-fix ("That doesn't look
 * like a key: paste … again"), the backend's framing dropped. */
function splitRefusal(message: string): { title: string; body: string | null } {
  const text = message.replace(/^Error:\s*/, "").replace(/^invalid [a-z][a-z ]*:\s*/, "");
  const at = text.indexOf(": ");
  if (at < 0) return { title: text, body: null };
  const body = text.slice(at + 2);
  return { title: `${text.slice(0, at)}.`, body: body.charAt(0).toUpperCase() + body.slice(1) + "." };
}
