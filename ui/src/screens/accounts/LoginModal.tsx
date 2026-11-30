/**
 * Sign in to one App's folder (moved out of Profiles.tsx, its size
 * budget): the one shared sign-in queue card, opened in a terminal.
 *
 * AJ-E3619 (D-126 batch 1, rank 4): the App's own logo in the header,
 * the three steps as step marks under the title, the actions in the
 * dialog's fixed foot.
 */
import { Modal } from "../../components/form";
import { LoginQueueCard } from "../../components/LoginQueueCard";
import { StepMarks } from "../../components/StepMarks";
import { ToolLogo } from "../../components/ToolLogo";
import { cliAppName } from "../../lib/app-name";
import { providerDisplayName } from "../../lib/providers";
import type { AccountInfo } from "../../types/generated/AccountInfo";

export function LoginModal({
  account,
  openTerminal,
  onClose,
}: {
  account: AccountInfo;
  openTerminal: (id: string, title: string, options?: { account?: string }) => void;
  onClose: () => void;
}) {
  const tool = providerDisplayName(account.provider);
  return (
    <Modal
      logo={<ToolLogo tool={account.provider} kind="cli" size={40} />}
      title={`Sign in to ${account.label}`}
      subtitle={`${tool} CLI · AI Juggler never sees your password`}
      form
      marks={<StepMarks steps={["Start sign-in", "Follow its prompts", "Back here"]} step={0} testId="login-marks" />}
      onClose={onClose}
    >
      {/* AJ-E308 Req.3: the ONE shared queue card — no alerts, no
          unhandled rejections; polls and auto-detects. */}
      <LoginQueueCard
        accountId={account.id}
        label={account.label}
        providerName={tool}
        initialState={account.login_state}
        onSpawned={(terminalId) => {
          openTerminal(terminalId, `Sign in · ${cliAppName(account.provider, account.label)}`, { account: account.id });
          onClose();
        }}
        onCancel={onClose}
        onDone={onClose}
      />
    </Modal>
  );
}
