/**
 * D-136 — the words of Bot's panel and page (labels, menus, sheets, the
 * confirm card), apart from the sentences code composes from the records
 * (`bot-words.ts`, which re-exports these).
 */
import { clock, dayWords } from "./time-words";
import { THIS_MACHINE_IN_TEXT } from "./machine-words";

/** The fixed answers (ADR-0034 §6.1, §6.6). */
export const OUT_OF_SCOPE = "I answer questions about what’s happening in AI Juggler. For coding, ask your agent.";
export const HELP = "I’m your AI assistant for everything AI Juggler sees. I answer from AI Juggler’s own records: your sessions, tasks, pools and usage, with a link to each. Ask what needs you, what finished, what’s running or how much room an account has.";

export const WORDS = {
  title: "Bot",
  iconTip: "Bot",
  placeholder: "Ask about your sessions, tasks, pools or usage…",
  placeholderAbout: (name: string) => `Ask about ${name}…`,
  placeholderPost: "Ask about this post…",
  placeholderThese: "Ask about these…",
  askLabel: "Ask",
  plusLabel: "More ways to ask",
  newTopic: "New topic",
  newTopicTip: "Bot stops using what came before for follow-ups. Nothing is deleted.",
  topicDivider: (at: number) => `New topic · ${clock(at)}`,
  topicNote: "Follow-ups start fresh from here. Nothing above is deleted.",
  searchLabel: "Search the conversation",
  expandLabel: "Expand to the Bot page",
  // AJ-E3834: the pin. Its name stays; pressed means docked.
  pinLabel: "Keep Bot beside the page",
  dockLabel: "Keep Bot beside the page",
  floatLabel: "Float Bot over the page",
  pinHint: "Pin to keep Bot beside the page.",
  pinHintClose: "Close the hint",
  moreLabel: "More",
  closeLabel: "Close",
  aboutChip: "About:",
  widen: "Ask about everything",
  looked: "Looked at",
  goTo: "Go to it",
  watch: "Watch…",
  earlier: (since: number | null) => (since ? `Earlier, since ${new Date(since).toLocaleDateString([], { day: "numeric", month: "short" })}` : "Earlier"),
  earlierPlain: "Earlier",
  askedBefore: (at: number, now: number) => `You asked this ${dayWords(at, now) === "Yesterday" ? "yesterday" : `on ${dayWords(at, now)}`}. Here’s how it stands now:`,
  then: "then",
  now: "now",
  gone: "No longer here",
  more: (n: number) => `and ${n} more`,
  /** 0.5.6: an answer's records past its first five. */
  showAll: (n: number) => `Show all ${n}`,
  showMore: (n: number) => `Show ${n} more`,
  footnote: `Your questions stay on ${THIS_MACHINE_IN_TEXT}.`,
  /** D-144: the records an answer it couldn't check looked at. */
  checkedRecords: "What I checked",
  // The empty state: what Bot does today (D-136 point 1).
  eyebrow: "Bot",
  emptyTitle: "Ask about your work",
  emptyLead: "Your AI assistant for everything AI Juggler sees. It answers from AI Juggler’s own records and links to each one.",
  can: [
    { mark: "yes", text: "Answers questions about your sessions, tasks, pools and usage" },
    { mark: "yes", text: "Sets a watch, after you confirm it" },
    { mark: "no", text: "Doesn’t talk to your agents or change anything else" },
    { mark: "later", text: "Bot will do more in a later version." },
  ] as const,
  tryOne: "Try one",
  examples: ["What needs me?", "What finished today?", "What’s blocked?"] as const,
  watchSession: "Watch a session…",
  // The menus.
  remember: "Remember this…",
  rememberHint: "Your words, kept as a name or a note",
  watchHint: "Get told when it finishes or asks",
  whatBotRemembers: "What Bot remembers",
  openPage: "Open the Bot page",
  // D-157 (amended): Bot's answers are on by default; Beta is never said.
  betaSwitch: "Bot’s AI",
  betaOff: "Off: Bot shows how to set it up",
  betaOn: "On: Bot answers your questions",
  clear: "Clear the conversation…",
  clearHint: `Deletes it from ${THIS_MACHINE_IN_TEXT}`,
  settingsAi: "Settings › AI",
  // The written answer's region name (D-172: no "Written by AI" label).
  writtenLabel: "Bot’s answer",
  howMade: "How this was made",
  madeBy: (model: string) => `${model}, on ${THIS_MACHINE_IN_TEXT}. Nothing was sent anywhere.`,
  madeCheck: (n: number) => `Every name, number and state in it was found in ${n === 1 ? "record 1" : `records 1–${n}`}. An answer that fails this check is never shown: Bot says it doesn’t know, with the records it checked.`,
  wrong: "This is wrong",
  // AJ-E1548 #2: what marking it does, said where it collapses.
  wrongMarked: "Marked wrong: Bot won’t use it in this conversation.",
  wrongKept: `“This is wrong” is kept on ${THIS_MACHINE_IN_TEXT} only.`,
  undo: "Undo",
  askAgain: "Ask again",
  askAgainHint: "Asks the same question again, saying the last answer was wrong",
  copy: "Copy",
  // The clear sheet (its own backup words: CLEAR_AND_BACKUPS).
  clearTitle: "Clear the whole conversation?",
  clearBody: (n: number, since: number | null) =>
    `Deletes every question and answer from ${THIS_MACHINE_IN_TEXT}${n > 0 ? `: ${n} ${n === 1 ? "question" : "questions"}${since ? ` since ${new Date(since).toLocaleDateString([], { day: "numeric", month: "short" })}` : ""}` : ""}. You can’t undo this.`,
  clearStays: (notes: number, watches: number) => `Your ${notes} ${notes === 1 ? "note" : "notes"} and ${watches} ${watches === 1 ? "watch" : "watches"} stay.`,
  clearStaysLink: "What Bot remembers",
  clearButton: "Clear conversation",
  cancel: "Cancel",
  // Find.
  findPlaceholder: "Find in the conversation",
  // It counts answers (a turn whose question, answer or records hold the
  // words), not rows: the 0.5 walk's N-07 read "1 of 1" as one row.
  findCount: (at: number, n: number) => (n === 0 ? "No answers match" : `${at} of ${n} ${n === 1 ? "answer" : "answers"}`),
  findUp: "Previous match",
  findDown: "Next match",
  done: "Done",
  // The page.
  pageLead: `One conversation · on ${THIS_MACHINE_IN_TEXT} only`,
  tabConversation: "Conversation",
  tabMemory: "What Bot remembers",
  backToPanel: "Back to the panel",
  watchesBotSet: "Watches",
  watchesLink: "Watches",
  all: (n: number) => `All ${n}`,
  // The confirm card (D-136 point 5).
  confirmEyebrow: "Confirm · New watch",
  tellMeWhen: "Tell me when it",
  watchButton: "Watch",
  change: "Change…",
  actsOnly: "Bot acts only through a card like this, after you confirm.",
  watchSet: (words: string) => `Watching: ${words}`,
  outOfScope: OUT_OF_SCOPE,
  help: HELP,
  // AJ-E3804 R3: a running answer, and Stop.
  thinking: "Thinking…",
  stillThinking: "Still thinking…",
  stopping: "Stopping…",
  stopLabel: "Stop the answer",
  stopTip: "Stop the answer (Esc)",
  stopped: "Stopped.",
  stoppedRest: " You stopped this answer, so nothing from it was kept.",
  // AJ-E3805 R4 (D-144): finding records is Search's.
  findYourself: "To find records yourself, use",
  searchButton: (keys: string) => `Search (${keys})`,
  answered: (said: string) => `Bot: ${said}`,
};

