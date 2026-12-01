/**
 * AJ-E3403 — one composer for the sessions AI Juggler can answer (the Bot
 * panel's box in the design refs: one box, a + for a picture, a round
 * Send). Several lines (Return makes a new one, ⌘↩ sends); pictures
 * pasted, dropped or picked, as chips with ✕, checked before they go
 * (PNG, JPEG, GIF, WebP, within the route's size); `/` for the tool's
 * commands and `@` for the project's files (`composer-picker`); one
 * muted line under it saying where the message goes. Only the user's
 * Send sends (`replySend`).
 */
import { useEffect, useRef, useState, type ClipboardEvent, type DragEvent, type JSX, type KeyboardEvent } from "react";
import { errorText } from "../../lib/bridge";
import { messagesTyping } from "../../lib/ipc/messages";
import { replyFiles, replySend, type ReplyCapsInfo, type ReplyImageInput, type ReplySentInfo } from "../../lib/ipc/reply";
import { commandItems, fileItems, noteUsed, pickInto, PickerList, triggerAt, type Item, type Trigger } from "./composer-picker";

type Chip = ReplyImageInput & { id: number; name: string };

/** Why a picture can't go, or null. */
export function pictureRefusal(caps: ReplyCapsInfo, file: { type: string; size: number }, count: number): string | null {
  const images = caps.images;
  if (!images) return caps.images_why ?? "Pictures can't go to this session";
  if (!images.media_types.includes(file.type)) return "Pictures are PNG, JPEG, GIF or WebP";
  if (file.size > images.max_bytes) return `A picture is at most ${Math.round(images.max_bytes / 1_000_000)} MB`;
  if (count >= images.max_count) return `At most ${images.max_count} pictures at a time`;
  return null;
}

function readPicture(file: File): Promise<string> {
  return new Promise((resolve, reject) => {
    const reader = new FileReader();
    reader.onload = () => {
      const url = typeof reader.result === "string" ? reader.result : "";
      resolve(url.slice(url.indexOf(",") + 1));
    };
    reader.onerror = () => reject(reader.error ?? new Error("unreadable"));
    reader.readAsDataURL(file);
  });
}

let nextChip = 0;

export function Composer({ sessionId, caps, speaker, onSent, initial = "", onDraft, focusOnOpen = false }: {
  sessionId: string;
  caps: ReplyCapsInfo;
  speaker: string;
  onSent?: (sent: ReplySentInfo) => void;
  /** AJ-E3404: what was typed before (the reply area keeps it while the route comes and goes). */
  initial?: string;
  /** AJ-E3404: what is typed now, for Go to's copy should the route go away. */
  onDraft?: (text: string) => void;
  /** AJ-E3405: the quick-reply sheet puts the keyboard in the box. */
  focusOnOpen?: boolean;
}): JSX.Element {
  const box = useRef<HTMLTextAreaElement | null>(null);
  const picker = useRef<HTMLInputElement | null>(null);
  const [text, setText] = useState(initial);
  useEffect(() => onDraft?.(text), [text, onDraft]);
  useEffect(() => {
    if (focusOnOpen) box.current?.focus();
  }, [focusOnOpen]);
  const [chips, setChips] = useState<Chip[]>([]);
  // A picture refused is a calm line; a send that failed, an error.
  const [note, setNote] = useState<{ text: string; failed: boolean } | null>(null);
  const [busy, setBusy] = useState(false);
  const [trigger, setTrigger] = useState<Trigger | null>(null);
  const [items, setItems] = useState<Item[]>([]);
  const [index, setIndex] = useState(0);

  // The `@` list asks the backend as the words after `@` change.
  useEffect(() => {
    if (trigger?.kind !== "file" || !caps.files) return undefined;
    let live = true;
    const timer = setTimeout(() => {
      void replyFiles(sessionId, trigger.query).then((files) => live && setItems(fileItems(files)), () => live && setItems([]));
    }, 120);
    return () => {
      live = false;
      clearTimeout(timer);
    };
  }, [trigger, caps.files, sessionId]);

  const update = (next: string, caret: number) => {
    // E18: a delivered message waits while the user types here.
    if ((next.trim() !== "") !== (text.trim() !== "")) void messagesTyping(sessionId, next.trim() !== "");
    setText(next);
    const found = triggerAt(next, caret);
    const usable = found && ((found.kind === "slash" && caps.commands.length > 0) || (found.kind === "file" && caps.files)) ? found : null;
    setTrigger(usable);
    setIndex(0);
    if (usable?.kind === "slash") setItems(commandItems(caps.commands, usable.query));
  };

  const pick = (item: Item) => {
    const field = box.current;
    if (!trigger || !field) return;
    if (trigger.kind === "slash") noteUsed(item.value);
    const next = pickInto(text, field.selectionStart, trigger, item.value);
    setText(next.text);
    setTrigger(null);
    requestAnimationFrame(() => {
      field.focus();
      field.setSelectionRange(next.caret, next.caret);
    });
  };

  const addPictures = async (files: File[]) => {
    let count = chips.length;
    const added: Chip[] = [];
    for (const file of files) {
      const why = pictureRefusal(caps, file, count);
      if (why) {
        setNote({ text: why, failed: false });
        continue;
      }
      try {
        added.push({ id: ++nextChip, name: file.name || "Pasted picture", media_type: file.type, data: await readPicture(file) });
        count += 1;
      } catch {
        setNote({ text: "That picture couldn't be read", failed: false });
      }
    }
    if (added.length > 0) setChips((now) => [...now, ...added]);
  };

  const send = () => {
    const message = text.trim();
    if (busy || caps.waiting || (!message && chips.length === 0)) return;
    setBusy(true);
    setNote(null);
    void replySend(sessionId, message, chips.map(({ media_type, data }) => ({ media_type, data }))).then(
      (sent) => {
        setBusy(false);
        setText("");
        setChips([]);
        void messagesTyping(sessionId, false);
        onSent?.(sent);
      },
      (cause) => {
        setBusy(false);
        setNote({ text: errorText(cause), failed: true });
      },
    );
  };

  const onKeyDown = (event: KeyboardEvent<HTMLTextAreaElement>) => {
    if (trigger && items.length > 0 && ["ArrowDown", "ArrowUp", "Enter", "Tab"].includes(event.key) && !event.metaKey && !event.ctrlKey) {
      event.preventDefault();
      if (event.key === "ArrowDown") setIndex((index + 1) % items.length);
      else if (event.key === "ArrowUp") setIndex((index - 1 + items.length) % items.length);
      else pick(items[index]!);
      return;
    }
    if (trigger && event.key === "Escape") {
      event.preventDefault();
      event.stopPropagation();
      setTrigger(null);
      return;
    }
    if (event.key === "Enter" && (event.metaKey || event.ctrlKey)) {
      event.preventDefault();
      event.stopPropagation();
      send();
    }
  };

  const onPaste = (event: ClipboardEvent<HTMLTextAreaElement>) => {
    const files = [...event.clipboardData.files].filter((file) => file.type.startsWith("image/"));
    if (files.length === 0) return;
    event.preventDefault();
    void addPictures(files);
  };
  const onDrop = (event: DragEvent<HTMLDivElement>) => {
    const files = [...event.dataTransfer.files];
    if (files.length === 0) return;
    event.preventDefault();
    void addPictures(files);
  };

  const steer = caps.steer;
  const placeholder = steer ? "Add to what it's doing…" : `Message ${speaker}…`;
  const canSend = !busy && !caps.waiting && (text.trim() !== "" || chips.length > 0);
  return (
    <div className="flex flex-col gap-1.5" data-testid="composer" data-route={caps.route ?? undefined}>
      <div className="relative rounded-2xl border border-hairline bg-surface-2 focus-within:border-accent/60" onDragOver={(event) => event.preventDefault()} onDrop={onDrop}>
        {trigger && <PickerList items={items} index={index} kind={trigger.kind} onPick={pick} />}
        {chips.length > 0 && (
          <ul className="flex flex-wrap gap-2 px-3 pt-3" aria-label="Pictures to send" data-testid="composer-chips">
            {chips.map((chip) => (
              <li key={chip.id} className="relative">
                <img src={`data:${chip.media_type};base64,${chip.data}`} alt={chip.name} className="size-14 rounded-lg border border-hairline object-cover" />
                <button type="button" onClick={() => setChips((now) => now.filter((one) => one.id !== chip.id))} className="absolute -right-1.5 -top-1.5 inline-flex size-5 items-center justify-center rounded-full border border-hairline bg-surface text-label text-ink-2 outline-none hover:text-ink focus-visible:ring-1 focus-visible:ring-accent/60" aria-label={`Remove ${chip.name}`} data-testid="composer-chip-remove">
                  ✕
                </button>
              </li>
            ))}
          </ul>
        )}
        <textarea
          ref={box}
          rows={2}
          value={text}
          autoCorrect="off"
          autoCapitalize="off"
          spellCheck={false}
          aria-label={steer ? "Add to the running turn" : "Message"}
          placeholder={placeholder}
          className="composer-field block max-h-48 min-h-[3.25rem] w-full resize-none bg-transparent px-3.5 py-2.5 text-body leading-[1.5] text-ink outline-none placeholder:text-muted [field-sizing:content]"
          onChange={(event) => update(event.target.value, event.target.selectionStart)}
          onKeyDown={onKeyDown}
          onPaste={onPaste}
          onBlur={() => setTrigger(null)}
          data-testid="composer-input"
        />
        <div className="flex items-center gap-2 px-2 pb-2">
          <button
            type="button"
            onClick={() => picker.current?.click()}
            disabled={!caps.images}
            title={caps.images ? "Add a picture" : (caps.images_why ?? undefined)}
            aria-label="Add a picture"
            className="inline-flex size-7 items-center justify-center rounded-full text-[18px] leading-none text-ink-2 outline-none hover:bg-surface-3 hover:text-ink focus-visible:ring-1 focus-visible:ring-accent/60 disabled:cursor-not-allowed disabled:opacity-40"
            data-testid="composer-add-picture"
          >
            +
          </button>
          <input ref={picker} type="file" accept={caps.images?.media_types.join(",") ?? ""} multiple hidden onChange={(event) => void addPictures([...(event.target.files ?? [])]).then(() => (event.target.value = ""))} data-testid="composer-file" />
          <span className="min-w-0 flex-1 truncate text-label text-muted" data-testid="composer-voice">
            {caps.waiting ?? caps.voice}
          </span>
          <button type="button" onClick={send} disabled={!canSend} title="Send (⌘↩)" aria-label="Send" className="inline-flex size-8 items-center justify-center rounded-full bg-accent-fill text-white outline-none transition-opacity focus-visible:ring-2 focus-visible:ring-accent/60 disabled:cursor-not-allowed disabled:opacity-40" data-testid="composer-send">
            <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2.4" strokeLinecap="round" strokeLinejoin="round" aria-hidden="true">
              <path d="M12 19V5M5 12l7-7 7 7" />
            </svg>
          </button>
        </div>
      </div>
      {note && (
        <p role={note.failed ? "alert" : "status"} className={"px-1 text-label " + (note.failed ? "text-danger" : "text-ink-2")} data-testid="composer-note">
          {note.text}
        </p>
      )}
    </div>
  );
}
