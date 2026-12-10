/**
 * AJ-E2110 — Settings › Notifications: what reaches you in AI Juggler
 * and from the system, the digest's quiet hours, the Apps left out, and
 * (AJ-E2503) the projects and kinds muted from the notification centre.
 *
 * AJ-E3619 (D-126): the pane's own title and one line, then its sections
 * on the kit (`NotificationSettingsCard`); `settings-notifications` stays
 * the anchor a link or a search lands on.
 */
import type { JSX } from "react";
import { NotificationSettingsCard } from "../../components/NotificationSettings";
import { NoticeMutes } from "../../components/NoticeMutes";
import { useAccounts } from "./AccountsPane";
import { Pane, PaneSection } from "./parts";
import { GuideLink } from "../pools/StepHead";

export function NotificationsPane({ anchor }: { anchor?: string }): JSX.Element {
  const accounts = useAccounts();
  return (
    <Pane
      id="notifications"
      title="Notifications"
      anchor={anchor}
      head={
        <div className="flex flex-col gap-1">
          <h2 className="text-title text-ink">Notifications</h2>
          <p className="text-meta text-muted">
            Inside AI Juggler, Needs you and the bell show everything as it happens. Here you pick what reaches you outside it.{" "}
            {/* The guide's page opens now that the app may open it (rank 1's mock). */}
            <GuideLink guide="notifications" testId="notifications-learn">
              Learn more
            </GuideLink>
          </p>
        </div>
      }
    >
      <div id="settings-notifications" className="scroll-mt-4" data-settings-section="notifications">
        <NotificationSettingsCard accounts={accounts} />
      </div>
      {/* AJ-E2503: what the notification centre's ⋯ muted. */}
      <PaneSection id="notification-mutes" title="Muted" footer="Muted items still show in the bell, which keeps 30 days." card>
        <NoticeMutes />
      </PaneSection>
    </Pane>
  );
}
