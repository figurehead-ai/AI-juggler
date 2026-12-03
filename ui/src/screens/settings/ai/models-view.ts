/**
 * AJ-E3812 — what Settings › AI › Models shows, worked out from its three
 * reads (the list, the models on this Mac, the AI jobs' answer), with no
 * drawing: which model is recommended and what its button does, the
 * other models smallest first with at most one tag each, and each
 * job's row. Pure, so each state is a test of data.
 */
import type { AiJob, AiJobInfo } from "../../../lib/ipc/ai";
import type { CatalogModel, ModelsCatalog, ModelsInfo } from "../../../lib/ipc/models";
import type { ModelJob } from "../../../types/generated/ModelJob";
import type { ModelSpeed } from "../../../types/generated/ModelSpeed";
import type { ModelVerdict } from "../../../types/generated/ModelVerdict";
import { FIT, JOBS, VERDICT_WORDS, chipWords, listWords, memoryWords } from "./models-words";
import { toolSpec } from "../../../lib/tools";

/** The jobs a model card lists (attention is code, never the model's:
 * it shows only in Each job uses): the routed jobs. */
const MODEL_JOBS: readonly CardJob[] = ["review", "chat", "feed", "digest", "watches"];

/** A job a model card lists: every routed job but Bot reports, which
 * rides the digest's verdict (ADR-0042 §3). */
export type CardJob = Exclude<AiJob, "report">;

/** Every job's row in Each job uses, in the mock's order: AJ-E3826
 * (D-149 #4) shows each job's real state, attention hints included (on,
 * built from the facts), never only the jobs a model passes. */
export const JOB_ROWS: readonly ModelJob[] = ["review", "chat", "attention", "feed", "digest", "watches"];

/** The verdict a job is routed on: Bot reports ride the digest's
 * (ADR-0042 §3). */
export function verdictJob(job: ModelJob | "report"): ModelJob {
  return job === "report" ? "digest" : job;
}

export function verdictOf(model: CatalogModel, of: ModelJob | "report") {
  const job = verdictJob(of);
  return model.verdicts.find((verdict) => verdict.job === job) ?? { job, verdict: "not_tested" as const, note: null };
}

function passed(model: CatalogModel, job: ModelJob | "report"): boolean {
  const { verdict } = verdictOf(model, job);
  return verdict === "beta" || verdict === "ships";
}

/** The jobs it passed, and the ones it didn't yet (attention aside).
 * AJ-E3826: a job this version doesn't have (`absent`, off) is in
 * neither: a card never offers what Use it can't turn on. */
export function jobsOf(model: CatalogModel, absent: readonly AiJob[] = []): { passed: CardJob[]; notYet: CardJob[] } {
  const here = MODEL_JOBS.filter((job) => !absent.includes(job));
  return {
    passed: here.filter((job) => passed(model, job)),
    notYet: here.filter((job) => !passed(model, job)),
  };
}

/** The jobs this version doesn't have now (off: not built yet, or
 * paused by an update). */
export function absentJobs(jobs: readonly AiJobInfo[] | null): AiJob[] {
  return (jobs ?? []).filter((info) => info.state === "off").map((info) => info.job);
}

/** A verdict's word for a job (D-157, amended: every job is on by
 * default, so a model that passed one as `beta` is "Works", its note
 * saying how often it was wrong; Beta is never said). */
export function verdictWord(verdict: ModelVerdict): string {
  return VERDICT_WORDS[verdict];
}

/** A job this version has (AJ-E3826: one that isn't built yet is never
 * promised). */
function present(jobs: readonly AiJobInfo[] | null | undefined, job: AiJob): boolean {
  return jobs?.find((info) => info.job === job)?.state !== "off";
}

/** The jobs it passed whose switch the user turned off: what Use it turns
 * back on (D-157: none needs turning on otherwise). */
export function offJobs(model: CatalogModel, jobs?: readonly AiJobInfo[] | null): CardJob[] {
  return MODEL_JOBS.filter((job) => job !== "watches" && passed(model, job) && present(jobs, job) && jobs?.find((info) => info.job === job)?.beta_on === false);
}

/** D-157: the jobs it runs once it is here (its passed ones, not Watches,
 * which rides Bot's AI): what a Download starts, so its line names them. */
function defaultJobs(model: CatalogModel, jobs?: readonly AiJobInfo[] | null): CardJob[] {
  return MODEL_JOBS.filter((job) => job !== "watches" && passed(model, job) && present(jobs, job));
}

/** What the Recommended card's action is. For a model on this Mac: Use
 * it (jobs switched off), In use (a job runs on it), Check this Mac (H42:
 * Bot's AI helper not set up, so nothing has been asked yet), Check again
 * (set up, but the engine didn't answer), else a quiet "Downloaded". */
type RecommendedAction = "use" | "in-use" | "check" | "unread" | "here" | "download" | "downloading" | "no-disk";

export interface Recommended {
  model: CatalogModel;
  /** The jobs switched off that its Use it turns back on (this
   * version's). */
  turnsOn: AiJob[];
  /** D-157: the jobs on by default it runs once downloaded. */
  runs: AiJob[];
  /** The jobs this version doesn't have now (its card leaves them out). */
  absent: AiJob[];
  action: RecommendedAction;
  /** The reason is "the smallest that passed" (else "passed the most"). */
  smallest: boolean;
}

const SPEED_RANK: Record<ModelSpeed, number> = { quick: 0, moderate: 1, slow: 2 };

/** The downloadable models offered here, smallest first. */
function downloads(catalog: ModelsCatalog): CatalogModel[] {
  return catalog.models.filter((model) => model.offered && !model.built_in).sort((a, b) => (a.size_bytes ?? 0) - (b.size_bytes ?? 0));
}

function installedIds(installed: ModelsInfo | null): Set<string> {
  return new Set(installed?.installed.map((model) => model.id) ?? []);
}

/** H42: whether the engines wait on the one setup step: Bot's AI helper
 * isn't set up (AJ-E1547's gate: no helper starts until the user checks
 * or chooses), so Apple's AI was never checked and no engine has been
 * asked. The jobs' state then isn't unreadable: it waits on Check this
 * Mac. `helperSetUp` is `useHelperSetUp()`'s answer (`null`: not read). */
export function waitsForCheck(helperSetUp: boolean | null, catalog: ModelsCatalog | null): boolean {
  return helperSetUp === false && catalog?.mac?.apple_ai === "unchecked";
}

/** A job's engine was never asked because of that step. */
function waitsOnCheck(info: AiJobInfo, pending: boolean): boolean {
  return pending && info.state === "no_engine" && info.why === "unknown";
}

/** What the card says of a model on this Mac (H42: "In use" only when a
 * job runs on it, so the card and the Installed row never contradict). */
function hereAction(model: CatalogModel, jobs: readonly AiJobInfo[] | null, pending: boolean): RecommendedAction {
  if (offJobs(model, jobs).length > 0) return "use";
  if ((jobs ?? []).some((info) => (info.state === "ready" || info.state === "waiting") && info.model_id === model.id)) return "in-use";
  if (pending) return "check";
  if ((jobs ?? []).some((info) => info.state === "no_engine" && info.why === "unknown")) return "unread";
  return "here";
}

/** The recommended model and its action; with nothing recommended for
 * want of free disk, the model needing the least of it, its Download
 * held (the card says what it needs). `null`: nothing to show.
 * `pending`: `waitsForCheck`. */
export function recommended(catalog: ModelsCatalog, installed: ModelsInfo | null, jobs: readonly AiJobInfo[] | null, pending = false): Recommended | null {
  const pick = catalog.recommendation;
  const offered = downloads(catalog);
  const smallestId = offered[0]?.id;
  if (pick?.nothing === "not_enough_disk") {
    const short = [...offered].sort((a, b) => a.free_disk_needed_bytes - b.free_disk_needed_bytes)[0];
    return short ? { model: short, turnsOn: offJobs(short, jobs), runs: defaultJobs(short, jobs), absent: absentJobs(jobs), action: "no-disk", smallest: short.id === smallestId } : null;
  }
  const model = catalog.models.find((known) => known.id === pick?.model_id);
  if (!model) return null;
  const here = model.built_in || installedIds(installed).has(model.id);
  const download = installed?.download;
  const running = download?.id === model.id && ["running", "waiting", "verifying"].includes(download.state);
  let action: RecommendedAction = "download";
  if (here) action = hereAction(model, jobs, pending);
  else if (running) action = "downloading";
  return { model, turnsOn: offJobs(model, jobs), runs: defaultJobs(model, jobs), absent: absentJobs(jobs), action, smallest: model.id === smallestId };
}

/** The other models: offered downloads not on this Mac and not
 * the recommended one, smallest first. */
export function others(catalog: ModelsCatalog, installed: ModelsInfo | null, recommendedId: string | null): CatalogModel[] {
  const here = installedIds(installed);
  return downloads(catalog).filter((model) => !here.has(model.id) && model.id !== recommendedId);
}

export type ModelTag = "smallest" | "fastest";

/** At most one tag per model, from the data: the smallest download, then
 * the one quicker than every other left (none when two tie). */
export function tags(catalog: ModelsCatalog): Map<string, ModelTag> {
  const offered = downloads(catalog);
  const out = new Map<string, ModelTag>();
  if (offered.length < 2) return out;
  out.set(offered[0]!.id, "smallest");
  const rest = offered.slice(1).filter((model) => model.speed);
  const best = Math.min(...rest.map((model) => SPEED_RANK[model.speed!]));
  const quickest = rest.filter((model) => SPEED_RANK[model.speed!] === best);
  if (quickest.length === 1) out.set(quickest[0]!.id, "fastest");
  return out;
}

/** One line of the "Why it fits" checklist: met, its name, its value. */
export type FitRow = [ok: boolean, key: string, value: string];

/** The checklist for `model` on this Mac. */
export function fitRows(catalog: ModelsCatalog, model: CatalogModel, installed: ModelsInfo | null): FitRow[] {
  const mac = catalog.mac;
  if (!mac) return [];
  const memory = memoryWords(mac.memory_bytes, mac.memory_gb);
  const memoryRow: FitRow = [true, FIT.memory, FIT.needsMemory(memory, model.min_memory_gb)];
  if (model.built_in) return [[true, FIT.appleAi, FIT.on], memoryRow, [true, FIT.download, FIT.noDownload]];
  const chip: FitRow = [true, FIT.chip, FIT.needsChip(chipWords(mac.apple_silicon, mac.chip), model.min_chip)];
  const copy = installed?.installed.find((known) => known.id === model.id);
  if (copy) return [chip, memoryRow, [true, FIT.installed, FIT.installedOn(copy.size_bytes, dayOf(copy.installed_at_ms))]];
  const disk: FitRow = [mac.free_disk_bytes >= model.free_disk_needed_bytes, FIT.freeDisk, FIT.needsDisk(mac.free_disk_bytes, model.free_disk_needed_bytes)];
  return [chip, memoryRow, disk];
}

/** A day as "Nov 12" (the reader's own order). */
export function dayOf(ms: number): string {
  return new Date(ms).toLocaleDateString([], { month: "short", day: "numeric" });
}

/** The models a job may be picked for: on this Mac (Apple's, when it's
 * shown) and passed for that job (D-127). */
export function pickable(catalog: ModelsCatalog | null, installed: ModelsInfo | null, job: ModelJob | "report"): CatalogModel[] {
  const here = installedIds(installed);
  return (catalog?.models ?? []).filter((model) => (model.built_in || here.has(model.id)) && passed(model, job));
}

/** The model's display name by id, from the list or the installed rows. */
export function nameOf(id: string | null | undefined, catalog: ModelsCatalog | null, installed: ModelsInfo | null): string | null {
  if (!id) return null;
  return catalog?.models.find((model) => model.id === id)?.name ?? installed?.installed.find((model) => model.id === id)?.name ?? null;
}

/** Two letters for a model's tile ("Qw" for Qwen3 1.7B). */
export function initials(name: string): string {
  const letters = name.replace(/[^A-Za-z]/g, "");
  return `${letters.charAt(0).toUpperCase()}${letters.charAt(1).toLowerCase()}`;
}

/** AJ-E3826: whether a model is in use: some job runs on one (or is
 * getting it ready). Until then Recommended for this Mac leads; after,
 * Bot's AI does, and Recommended steps aside. */
export function modelInUse(jobs: readonly AiJobInfo[] | null): boolean {
  return (jobs ?? []).some((info) => info.state === "ready" || info.state === "waiting");
}

/** The model whose test notes explain a job's state: the one it runs on
 * or was picked for, else Automatic's (the recommendation), else the one
 * Bot uses, else Apple's, else the first listed. */
export function referenceModel(catalog: ModelsCatalog | null, jobs: readonly AiJobInfo[] | null, job?: ModelJob): CatalogModel | null {
  const models = catalog?.models ?? [];
  const byId = (id: string | null | undefined) => (id ? models.find((model) => model.id === id) : undefined);
  const own = jobs?.find((info) => info.job === job);
  const chat = jobs?.find((info) => info.job === "chat");
  return byId(own?.model_id) ?? byId(own?.pick) ?? byId(catalog?.recommendation?.model_id) ?? byId(chat?.model_id) ?? models.find((model) => model.built_in) ?? models[0] ?? null;
}

/** A job's row, worked out: its chip lit, its switch, its picker, and
 * its lines (D-149 #4: on, or off and why; never a bare "not yet";
 * D-157 and its amendment: every job on by default, never labelled Beta,
 * each with its own switch off and its tests' plain numbers). */
export interface JobRowView {
  /** The job runs (or is getting its model ready): the chip is lit. */
  on: boolean;
  /** Its switch: the user's off (D-157), shown wherever a model can
   * serve the job (D-127). */
  toggle: boolean;
  /** Its model picker (the routed jobs other than Bot's, which the card
   * above chooses). */
  picker: boolean;
  line: string;
  /** D-157: how the model it runs on did in our tests, in plain numbers
   * (the `models` section's note); null where the line already says it. */
  note: string | null;
  /** AJ-E3820 R5: which tools it covers, when only some ("For Claude Code
   * and Codex, in the terminal or their app…"); null for every tool or an
   * off job. */
  covers: string | null;
}

/** The note a model's tests give for `job`, from the `models` section. */
function noteFor(models: readonly CatalogModel[], reference: CatalogModel | null, job: ModelJob, want: (verdict: string) => boolean): string | null {
  const own = reference ? verdictOf(reference, job) : null;
  if (own && want(own.verdict) && own.note) return own.note;
  for (const model of models) {
    const verdict = verdictOf(model, job);
    if (want(verdict.verdict) && verdict.note) return verdict.note;
  }
  return null;
}

const line = (state: string, why: string | null | undefined): string => (why ? `${state} · ${why}` : state);

/** Why a job with no engine here is off: its reason, else the tests'
 * note for it, else that it needs a model. */
function noEngineWhy(job: ModelJob, info: AiJobInfo, models: readonly CatalogModel[], reference: CatalogModel | null): string | null {
  const reason = info.why ? JOBS.why[info.why] : undefined;
  if (reason) return reason;
  const own = reference ? verdictOf(reference, job) : null;
  if (reference && own?.note && !passed(reference, job)) return own.note;
  if (models.some((known) => passed(known, job))) return JOBS.needsModel;
  return noteFor(models, reference, job, (verdict) => verdict !== "beta" && verdict !== "ships");
}

/** A running job's model in words: "with …", "your pick: …" (D-157). */
function runsWith(info: AiJobInfo, model: string | null): string | null {
  if (!model) return null;
  return info.pick ? JOBS.onPickedPlain(model) : JOBS.onShips(model);
}

/** The note of the model a running job is on, else the reference's. */
function runningNote(job: ModelJob, info: AiJobInfo, models: readonly CatalogModel[], reference: CatalogModel | null): string | null {
  const own = models.find((model) => model.id === info.model_id);
  return (own ? verdictOf(own, job).note : null) ?? noteFor(models, reference, job, (verdict) => verdict === "beta" || verdict === "ships");
}

/** AJ-E3830 (0.5.2): Watches rides Bot's AI (the backend says Bot's
 * state): on while Bot's AI runs, its line the tests' note, and its switch
 * Bot's confirm card for a request read whole, on by default (D-157). Its
 * verdict stays "not yet": Bot fills the form, the user saves. 0.5.2 G72:
 * the row says its switch's state, and what it does then. */
function watchesRow(info: AiJobInfo, note: string | null, pending: boolean): JobRowView {
  const on = info.state === "ready" || info.state === "waiting";
  const card = info.beta_on;
  let off = line(JOBS.offLine, JOBS.watchesNeedBot);
  // H42: Bot's AI waits on the check, not on the user's switch.
  if (waitsOnCheck(info, pending)) off = line(JOBS.waiting, JOBS.waitsForCheck);
  return {
    on,
    toggle: on,
    picker: false,
    line: on ? line(JOBS.on, card ? JOBS.watchesCardLine : note) : off,
    note: on && card ? note : null,
    covers: on ? (card ? JOBS.watchesCardOn : JOBS.watchesCard) : null,
  };
}

const passedVerdict = (verdict: string) => verdict === "beta" || verdict === "ships";

/** `pending`: `waitsForCheck` (H42). A job waiting on that check shows
 * no picker: D-127 hides what the setup can't use yet, and "disabled if
 * the user can clear it" would put a dead control beside the row's one
 * step; until the check, which models can run here isn't known (Apple's
 * isn't even listed), so a picker's choices would change under it. The
 * picker appears as soon as the check has run (H42, recorded in the 0.5.4
 * findings). */
export function jobRowView(job: ModelJob, info: AiJobInfo | undefined, catalog: ModelsCatalog | null, installed: ModelsInfo | null, reference: CatalogModel | null, pending = false): JobRowView {
  const none = { on: false, toggle: false, picker: false, line: "", note: null, covers: null };
  if (job === "attention") return { ...none, on: true, line: line(JOBS.on, JOBS.attention) };
  if (!info) return none;
  const models = catalog?.models ?? [];
  if (job === "watches" && info.state !== "off") return watchesRow(info, noteFor(models, reference, job, () => true), pending);
  const servable = ["ready", "waiting", "beta_off"].includes(info.state);
  const model = info.model_name ?? nameOf(info.pick ?? info.model_id, catalog, installed);
  const covers = info.state !== "off" && info.covers.length > 0 ? JOBS.covers(listWords(info.covers.map((tool) => toolSpec(tool).display_name))) : null;
  const base = { toggle: servable, picker: job !== "chat" && servable && pickable(catalog, installed, job).length > 0, covers };
  const row = (on: boolean, state: string, why: string | null, note: string | null = null): JobRowView => ({ ...base, on, line: line(state, why), note });
  switch (info.state) {
    case "off":
      return { ...row(false, JOBS.offLine, info.why === "not_built" ? JOBS.notBuilt : JOBS.paused), toggle: false };
    case "ready":
      return row(true, JOBS.on, runsWith(info, model), runningNote(job, info, models, reference));
    case "waiting":
      return row(true, JOBS.on, model ? JOBS.gettingReady(model) : null);
    case "beta_off":
      return row(false, JOBS.offLine, JOBS.switchedOff, noteFor(models, reference, job, passedVerdict));
    default:
      if (waitsOnCheck(info, pending)) return row(false, JOBS.waiting, JOBS.waitsForCheck);
      return row(false, JOBS.offLine, noEngineWhy(job, info, models, reference));
  }
}
