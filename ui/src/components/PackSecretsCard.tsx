import { primaryToolId } from "../lib/tools";
import { useCallback, useEffect, useState, type JSX } from "react";
import { Card, Chip } from "./primitives";
import { SwitchSetUpsCard } from "./SwitchSetUpsCard";
import { PACK_POLICY_ICONS, PACK_POLICY_OPTIONS, packPolicyRestatement, type PackPolicyWire } from "./PackPolicyChooser";
import { providerDisplayName } from "../lib/providers";
import { errorText } from "../lib/bridge";
import { redactionPolicyGet, redactionPolicySetGlobal, redactionPolicySetOverride, type RedactionInfoData } from "../lib/ipc/redaction";
import { PickRow, Picker, RadioCard, RadioCards, RowList } from "./controls";
import { Alert } from "./Alert";
import { RecommendedTag } from "./Pill";
import { Section } from "./Section";
import { LogoTile, ToolLogo } from "./ToolLogo";

/**
 * AJ-E309 Req.2 / AJ-E208 (D-14): Accounts → Pack secrets. The GLOBAL
 * choice (the same words as the first-run chooser) and one override
 * row per Provider in use ("Use global" clears it). Every write is
 * the user's click; an unset global says so plainly — the first
 * switch asks, nothing is assumed.
 */
export function PackSecretsCard({ providers }: { providers: string[] }): JSX.Element {
  const [info, setInfo] = useState<Record<string, RedactionInfoData>>({});
  const [status, setStatus] = useState<string | null>(null);
  const [error, setError] = useState<string | null>(null);
  const providerKey = providers.join("|");

  const reload = useCallback(async () => {
    const primary = primaryToolId();
    const targets = providers.length > 0 ? providers : primary ? [primary] : [];
    const rows = await Promise.all(
      targets.map(async (provider) => [provider, await redactionPolicyGet(provider)] as const),
    );
    setInfo(Object.fromEntries(rows));
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [providerKey]);

  useEffect(() => {
    void reload().catch((cause) => setError(errorText(cause)));
  }, [reload]);

  const first = Object.values(info)[0];
  const global = (first?.global ?? null) as PackPolicyWire | null;
  const wires: readonly PackPolicyWire[] = ["strip", "keep", "ask"];
  const storedOptions = PACK_POLICY_OPTIONS.filter((option) => option.value !== "decide_later");

  const run = async (action: () => Promise<void>, done: string) => {
    setError(null);
    setStatus(null);
    try {
      await action();
      await reload();
      setStatus(done);
    } catch (cause) {
      setError(errorText(cause));
    }
  };

  // AJ-E3619 rank 21 (D-126 batch 3): no second title inside the
  // section (CRD-2); the four-line paragraph cut to one line (SEC-2); the
  // choice the kit's RadioCards with each option's icon tile and the one
  // RecommendedTag (RC-3, retiring the hand-drawn tag; rank 25 named it);
  // each tool's row led by its own logo (RC-2).
  return (
    <>
      <Card className="flex flex-col gap-4 p-5" data-testid="pack-secrets">
        <p className="text-body text-ink-2">What another tool may read of keys and passwords in a conversation you switch or hand over to it.</p>
        <Section title="For every tool" help={global === null ? "Not chosen yet: your first switch to another tool asks" : "Unless a tool has its own below"} testId="pack-secrets-global">
          {global === null && <span className="sr-only" data-testid="pack-secrets-unset">Not chosen yet</span>}
          <RadioCards
            label="Keys and passwords, for every tool"
            value={global}
            onChange={(value) => {
              const picked = wires.find((wire) => wire === value);
              if (picked) void run(() => redactionPolicySetGlobal(picked), packPolicyRestatement(picked, "global", ""));
            }}
          >
            {storedOptions.map((option) => (
              <RadioCard
                key={option.value}
                value={option.value}
                align="start"
                logo={<LogoTile icon={PACK_POLICY_ICONS[option.value]} size={32} on={global === option.value} />}
                title={option.title.replace(" (recommended)", "")}
                sub={option.consequence}
              >
                {option.value === "strip" && (
                  <span className="mt-1.5 flex">
                    <RecommendedTag />
                  </span>
                )}
              </RadioCard>
            ))}
          </RadioCards>
        </Section>
        {providers.length > 0 && (
          <Section title="Per tool" help="A tool here can have its own choice" testId="pack-secrets-overrides">
            <RowList>
              {providers.map((provider) => {
                const row = info[provider];
                const name = providerDisplayName(provider);
                return (
                  <PickRow key={provider} icon={<ToolLogo tool={provider} kind="cli" size={24} />} on={Boolean(row?.override)} testId="provider-redaction">
                    <span className="min-w-28 font-medium text-ink">{name}</span>
                    <Picker choice
                      size="sm"
                      value={row?.override ?? ""}
                      onChange={(value) =>
                        void run(
                          () => redactionPolicySetOverride(provider, value || null),
                          value ? `${name} now overrides the global choice.` : `${name} follows your global choice.`,
                        )
                      }
                      ariaLabel={`Keys and passwords for ${name}`}
                      options={[
                        { value: "", label: `Use my choice${global ? "" : " (not chosen yet)"}` },
                        ...storedOptions.map((option) => ({ value: option.value, label: option.title, icon: PACK_POLICY_ICONS[option.value] })),
                      ]}
                    />
                    {row?.override && <Chip tone="accent">Own choice</Chip>}
                  </PickRow>
                );
              })}
            </RowList>
          </Section>
        )}
        {status && (
          <p className="text-meta text-ink-2" role="status">
            {status}
          </p>
        )}
        {error && <Alert level="broken">{error}</Alert>}
      </Card>
      <SwitchSetUpsCard />
    </>
  );
}
