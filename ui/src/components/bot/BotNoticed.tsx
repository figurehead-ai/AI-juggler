/**
 * ADR-0042 §10.5–§10.6 (D-169) — at the top of What Bot remembers: the
 * Learn from how you use AI Juggler switch, What Bot noticed (each
 * observed preference with its why and its confidence words, Forget: not
 * learned again for 90 days; Forget all it noticed), and How Bot reports
 * (the report preferences the user set, Forget). The mock:
 * `AIJuggler-design-refs/feed-x-reports-055/5-memory`.
 *
 * Turning learning off asks once, with "Also forget what Bot learned"
 * ticked. Make it a rule (§7.4) opens the report-preference card filled
 * from the item, Edit the same card with its Change… open; Save writes a
 * stated preference (How Bot reports), and only Save does. They show on
 * an item a report preference can hold (D-127).
 */
import { useEffect, useState, type JSX } from "react";
import { LogoTile } from "../ToolLogo";
import { Switch } from "../../screens/settings/parts";
import { Checkbox } from "../controls";
import { IconEye, IconSparkle } from "./bot-icons";
import { THIS_MACHINE_IN_TEXT } from "../../lib/machine-words";
import { learningForget, learningForgetAll, learningGet, learningSet, reportPrefsForget, reportPrefsGet, type LearningInfo, type ReportPrefInfo } from "../../lib/ipc/learning";
import { botReportRule, type BotCard } from "../../lib/ipc/bot-cards";
import { BotReportCard } from "./BotReportCard";

export const NOTICED = {
  switchTitle: "Learn from how you use AI Juggler",
  switchHelp: `Bot notices what you pin, open, skip, ask and mark wrong, and adjusts its reports. Never your messages’ text or keys. On ${THIS_MACHINE_IN_TEXT} only.`,
  offTitle: "Stop learning from what you do?",
  offForget: "Also forget what Bot learned",
  offConfirm: "Turn off",
  cancel: "Cancel",
  noticed: "What Bot noticed",
  noticedHelp: "From what you do. Each says why.",
  forgetAll: "Forget all it noticed…",
  forgetAllConfirm: "Forget everything Bot noticed",
  forget: "Forget",
  forgotten: "Bot will stop using this and won’t learn it again for 90 days.",
  band: (band: string) => (band === "clear" ? "Clear pattern" : "Early sign"),
  reports: "How Bot reports",
  reportsHelp: "What you set for Bot’s reports.",
  youSet: "You set this",
  makeRule: "Make it a rule",
  edit: "Edit",
  noRule: "This can’t be a report rule now: what it’s about is gone.",
} as const;

const BUTTON = "inline-flex h-7 items-center rounded-lg px-2.5 text-meta font-medium text-ink-2 outline-none hover:bg-surface-2 focus-visible:ring-2 focus-visible:ring-accent/60";
const LIST = "rounded-[14px] bg-surface inset-ring-1 inset-ring-hairline/75";
const ROW = "grid grid-cols-[32px_minmax(0,1fr)_auto] items-center gap-x-3.5 px-3.5 py-3 [&+&]:border-t [&+&]:border-divider";

/** The emphasis subjects a report preference holds (ADR-0042 §6.1). */
const EMPHASIS = new Set(["needs", "failures", "finished", "tests", "changes", "tasks", "pools", "usage"]);

/** Whether an observed item can be a report rule (the backend's
 * `report_card::rule_of`, short of the name it reads): a group read or
 * skipped, a project, App, Account or pool followed, a part of the day. */
function ruleable(key: string, stance: string): boolean {
  const [, kind = "", id = "", group = "-"] = key.split(":");
  const subject = group !== "-" ? group : kind === "group" ? id : "";
  if (stance === "likes" || stance === "dislikes") return EMPHASIS.has(subject);
  if (stance === "cares_about") return ["project", "app", "account", "pool"].includes(kind);
  return stance === "rule";
}

/** One noticed item: its words and why, Make it a rule and Edit where a
 * report preference can hold it, Forget; the card they open under it. */
function NoticedRow({ item, onForget, onSaved }: { item: LearningInfo["items"][number]; onForget: () => void; onSaved: (prefs: ReportPrefInfo[]) => void }): JSX.Element {
  const [open, setOpen] = useState<{ card: BotCard | null; edit: boolean } | null>(null);
  const show = (edit: boolean) => void botReportRule(item.key).then((card) => setOpen({ card, edit }));
  return (
    <li className={ROW} data-testid="noticed-row">
      <LogoTile icon={IconSparkle} size={32} />
      <div className="min-w-0">
        <div className="text-body leading-snug text-ink-2">{item.label}</div>
        <div className="mt-0.5 text-meta text-muted">{NOTICED.band(item.band)} · {item.why}</div>
      </div>
      <span className="flex items-center">
        {ruleable(item.key, item.stance) && (
          <>
            <button type="button" className={BUTTON} aria-label={`${NOTICED.makeRule}: ${item.label}`} onClick={() => show(false)} data-testid="noticed-make-rule">{NOTICED.makeRule}</button>
            <button type="button" className={BUTTON} aria-label={`${NOTICED.edit}: ${item.label}`} onClick={() => show(true)} data-testid="noticed-edit">{NOTICED.edit}</button>
          </>
        )}
        <button type="button" className={BUTTON} aria-label={`${NOTICED.forget}: ${item.label}`} onClick={onForget}>{NOTICED.forget}</button>
      </span>
      {open && (
        <div className="col-span-3 mt-2.5">
          {open.card?.card === "report_prefs" ? (
            <BotReportCard changes={open.card.changes} labels={open.card.labels} edit={open.edit} onClose={() => setOpen(null)} onSaved={onSaved} />
          ) : (
            <output className="block text-meta text-muted">{NOTICED.noRule}</output>
          )}
        </div>
      )}
    </li>
  );
}

export function BotNoticed(): JSX.Element | null {
  const [info, setInfo] = useState<LearningInfo | null>(null);
  const [prefs, setPrefs] = useState<ReportPrefInfo[]>([]);
  const [asking, setAsking] = useState(false);
  const [alsoForget, setAlsoForget] = useState(true);
  const [allAsked, setAllAsked] = useState(false);
  const [said, setSaid] = useState<string | null>(null);
  useEffect(() => {
    void learningGet().then(setInfo);
    void reportPrefsGet().then(setPrefs);
  }, []);
  if (!info) return null;
  const turn = (on: boolean) => {
    if (on) void learningSet(true, false).then(setInfo);
    else setAsking(true);
  };
  return (
    <div className="mb-5 flex flex-col gap-5" data-testid="bot-noticed">
      <div className="flex flex-col gap-2 rounded-[14px] bg-surface px-3.5 py-3 inset-ring-1 inset-ring-hairline/75">
        <div className="flex items-center gap-3">
          <LogoTile icon={IconEye} size={32} />
          <div className="flex grow flex-col">
            <span className="text-body font-medium text-ink">{NOTICED.switchTitle}</span>
            <span className="text-meta text-muted">{NOTICED.switchHelp}</span>
          </div>
          <Switch checked={info.on} onChange={turn} label={NOTICED.switchTitle} testId="learning-switch" />
        </div>
        {asking && (
          <fieldset className="flex flex-wrap items-center gap-3 pl-[44px]" data-testid="learning-off">
            <legend className="float-left text-meta text-ink">{NOTICED.offTitle}</legend>
            <label className="inline-flex items-center gap-1.5 text-meta text-ink-2">
              <Checkbox checked={alsoForget} onChange={(event) => setAlsoForget(event.target.checked)} />
              {NOTICED.offForget}
            </label>
            <button type="button" className={BUTTON} onClick={() => { setAsking(false); void learningSet(false, alsoForget).then(setInfo); }}>{NOTICED.offConfirm}</button>
            <button type="button" className={BUTTON} onClick={() => setAsking(false)}>{NOTICED.cancel}</button>
          </fieldset>
        )}
      </div>
      {info.items.length > 0 && (
        <section className="flex flex-col gap-2.5" aria-label={NOTICED.noticed}>
          <div className="flex items-baseline gap-2.5">
            <h3 className="text-section font-semibold text-ink">{NOTICED.noticed}</h3>
            <span className="text-meta text-muted">{info.items.length}</span>
            <span className="text-meta text-muted">{NOTICED.noticedHelp}</span>
            <button type="button" className={BUTTON + " ml-auto text-danger"} data-testid="learning-forget-all"
              onClick={() => (allAsked ? void learningForgetAll().then((next) => { setInfo(next); setAllAsked(false); }) : setAllAsked(true))}>
              {allAsked ? NOTICED.forgetAllConfirm : NOTICED.forgetAll}
            </button>
          </div>
          <ul className={LIST}>
            {info.items.map((item) => (
              <NoticedRow key={item.key} item={item} onSaved={setPrefs} onForget={() => void learningForget(item.key).then((next) => { setInfo(next); setSaid(NOTICED.forgotten); })} />
            ))}
          </ul>
          {said && <output className="block text-meta text-muted">{said}</output>}
        </section>
      )}
      {prefs.length > 0 && (
        <section className="flex flex-col gap-2.5" aria-label={NOTICED.reports}>
          <div className="flex items-baseline gap-2.5">
            <h3 className="text-section font-semibold text-ink">{NOTICED.reports}</h3>
            <span className="text-meta text-muted">{prefs.length}</span>
            <span className="text-meta text-muted">{NOTICED.reportsHelp}</span>
          </div>
          <ul className={LIST}>
            {prefs.map((pref) => (
              <li key={pref.key} className={ROW} data-testid="report-pref-row">
                <LogoTile icon={IconSparkle} size={32} />
                <div className="min-w-0">
                  <div className="text-body leading-snug text-ink-2">{pref.label}</div>
                  <div className="mt-0.5 text-meta text-muted">{NOTICED.youSet}</div>
                </div>
                <button type="button" className={BUTTON} aria-label={`${NOTICED.forget}: ${pref.label}`} onClick={() => void reportPrefsForget(pref.key).then(setPrefs)}>{NOTICED.forget}</button>
              </li>
            ))}
          </ul>
        </section>
      )}
    </div>
  );
}
