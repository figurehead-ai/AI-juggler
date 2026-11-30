/**
 * AJ-E3619 (D-126, WIZ-8): Settings › Notifications' "Looks like this":
 * the notification the row in hand would send, in the words the backend
 * writes (`notification-kinds`), with Send a test (AJ-E2904) under it and
 * the one line on the system's own permission. The row last focused or
 * changed is the one shown; the preview is never a control.
 */
import { useState, type JSX } from "react";
import { FlowPreview } from "./FlowPreview";
import { LogoTile } from "./ToolLogo";
import { IconJuggler } from "./icons";
import { IconBell } from "./icons-actions";
import { Alert } from "./Alert";
import { Button } from "./primitives";
import { errorText } from "../lib/bridge";
import { notificationsSendTest } from "../lib/ipc/notifications";
import { KINDS, type NotifyKind } from "./notification-kinds";

export function NotificationPreview({ kind, onStatus }: { kind: NotifyKind; onStatus: (status: string | null, error: string | null) => void }): JSX.Element {
  const [sent, setSent] = useState<string | null>(null);
  const sendTest = () => {
    setSent(null);
    notificationsSendTest().then(setSent, (cause: unknown) => onStatus(null, errorText(cause)));
  };
  const { example } = KINDS[kind];
  return (
    <div className="flex min-w-0 flex-col gap-3" data-testid="notify-preview">
      <FlowPreview
        label="Looks like this"
        testId="notify-preview-card"
        hero={{
          logo: <LogoTile icon={IconJuggler} size={32} on />,
          eyebrow: (
            <>
              <span className="min-w-0 flex-1 truncate font-medium text-ink-2">AI Juggler</span>
              <span>now</span>
            </>
          ),
          title: example.title,
          sub: example.line,
          wrap: true,
        }}
      />
      <div className="flex flex-wrap items-center gap-2">
        <Button size="sm" variant="secondary" onClick={sendTest} data-testid="notify-send-test">
          <IconBell aria-hidden="true" width={14} height={14} />
          Send a test
        </Button>
        {sent && (
          <output className="text-label text-ink-2" data-testid="notify-test-sent">
            {sent}
          </output>
        )}
      </div>
      <Alert level="info" live={null} testId="notify-allow">
        None showing? Allow AI Juggler in System Settings › Notifications.
      </Alert>
    </div>
  );
}
