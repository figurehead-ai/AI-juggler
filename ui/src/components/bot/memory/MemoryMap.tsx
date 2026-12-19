/**
 * 0.5.6 — the map of Bot's world model, around one node, a few steps at a
 * time (the backend keeps the strongest links per node per step, at most
 * 60 nodes: never the whole graph). Nodes coloured by family, each link
 * with its words; drag to pan, the wheel or + and − to zoom, the arrow
 * keys move between nodes; a node opens the same detail as a list row,
 * Centre here steps out from it, and Find jumps to a node. Nodes are real
 * buttons over the drawn links (the pool canvas's way); the list holds
 * the same items as text. Loaded only when the Map is chosen.
 *
 * 0.5.8: the chosen node's column beside the map hides and shows like
 * every page's side column (its own toggle, inside it at its first row's
 * left, ⌥⌘B, its slim edge; remembered for the map). Too narrow for it beside the map, it
 * folds to the edge, and choosing a node floats it over the map.
 */
import { useEffect, useMemo, useRef, useState, type JSX, type KeyboardEvent, type PointerEvent, type WheelEvent } from "react";
import { Segmented } from "../../controls";
import { CanvasToolbar } from "../../../pages/pool/CanvasToolbar";
import { memoryPage, worldNeighbourhood, type BotMemoryItemInfo, type BotMemoryMapInfo } from "../../../lib/ipc/bot-memory-screen";
import type { BotMapNodeInfo } from "../../../types/generated/BotMapNodeInfo";
import { neighbour, zoomAt, type View } from "../../../pages/pool/layout";
import { BOX_H, BOX_W, FAMILY_HUE, familyFill, familyOf, fitMap, fitName, placeNodes, type Family } from "./map-layout";
import { MemoryDetail } from "./MemoryDetail";
import { kindWord, MEMORY } from "./memory-words";
import { IconSearch } from "../bot-icons";
import { SIDE_PANEL_ID, SideEdge, SideFloat, SidePanelToggle, useSideColumn } from "../../SidePanelToggle";
import { revealSide } from "../../../lib/side-panel";
import { Bone } from "../../skeleton";

const HEIGHT = 520;
/** Under this width of its own the map draws no column beside it. */
const SIDE_FROM = 860;
const SIDE_LABEL = "The chosen node";
const PER_HOP = 6;
const FAMILIES: { family: Family; words: string }[] = [
  { family: "memory", words: "Kept memories" },
  { family: "asked", words: "Questions and topics" },
  { family: "fact", words: "Facts and rules" },
  { family: "record", words: "Your records" },
];

type Arrow = "ArrowUp" | "ArrowDown" | "ArrowLeft" | "ArrowRight";
const isArrow = (key: string): key is Arrow => key === "ArrowUp" || key === "ArrowDown" || key === "ArrowLeft" || key === "ArrowRight";

function Find({ onPick }: { onPick: (key: string) => void }): JSX.Element {
  const [words, setWords] = useState("");
  const [found, setFound] = useState<{ words: string; items: BotMemoryItemInfo[] }>({ words: "", items: [] });
  const w = words.trim();
  useEffect(() => {
    let live = true;
    // Read as typing pauses; nothing read for no words.
    const timer = window.setTimeout(() => {
      if (w) void memoryPage({ tier: null, sort: null, subject: null, words: w }, { cursor: null, limit: 6 }).then((p) => live && setFound({ words: w, items: p.items }));
    }, 200);
    return () => {
      live = false;
      window.clearTimeout(timer);
    };
  }, [w]);
  const shown = w && found.words === w ? found.items : [];
  return (
    <div className="relative">
      <label className="flex h-8 w-[240px] items-center gap-2 rounded-[10px] bg-fill px-2.5 text-meta inset-ring-1 inset-ring-hairline/75 focus-within:ring-2 focus-within:ring-accent/60">
        <IconSearch width={14} height={14} aria-hidden="true" className="text-faint" />
        <input type="search" autoCorrect="off" autoCapitalize="off" spellCheck={false} className="min-w-0 grow bg-transparent text-ink outline-none placeholder:text-faint" placeholder="Find a node" aria-label="Find a node on the map" value={words} onChange={(e) => setWords(e.target.value)} data-testid="bot-map-find" />
      </label>
      {shown.length > 0 && (
        <ul className="absolute top-9 right-0 z-40 flex w-[320px] flex-col rounded-[14px] bg-overlay p-1 shadow-card inset-ring-1 inset-ring-hairline/75" aria-label="Found">
          {shown.map((item) => (
            <li key={item.key}>
              <button
                type="button"
                className="w-full truncate rounded-lg px-2.5 py-1.5 text-left text-meta text-ink-2 outline-none hover:bg-hover focus-visible:ring-2 focus-visible:ring-accent/60"
                onClick={() => {
                  onPick(item.key);
                  setWords("");
                }}
              >
                {item.text}
              </button>
            </li>
          ))}
        </ul>
      )}
    </div>
  );
}

/** What the chosen node's column holds, beside the map or floated over it. */
function ChosenNode({ chosen, focus, now, onFocus }: { chosen: BotMapNodeInfo | null; focus: string | undefined; now: number; onFocus: (key: string) => void }): JSX.Element {
  // In the side column, its toggle starts the first row (0.5.10: inside
  // the column, never in the page's header).
  return chosen ? (
    <>
      <div className="flex items-center gap-2">
        <SidePanelToggle page="bot-map" />
        <span className="size-2 rounded-full" style={{ background: FAMILY_HUE[familyOf(chosen.kind)] }} aria-hidden="true" />
        <span className="text-label text-muted">{kindWord(chosen.kind)}</span>
        <span className="grow" />
        {chosen.key !== focus && (
          <button type="button" className="rounded text-meta font-medium text-accent-hi outline-none hover:underline focus-visible:ring-2 focus-visible:ring-accent/60" onClick={() => onFocus(chosen.key)} data-testid="bot-map-centre">
            Centre here
          </button>
        )}
      </div>
      <h3 className="text-section font-semibold text-ink">{chosen.name}</h3>
      {chosen.item ? <MemoryDetail key={chosen.key} itemKey={chosen.key} now={now} onMap={onFocus} narrow /> : <p className="text-meta text-muted">One of your records, read fresh each time. {chosen.more > 0 ? `${chosen.more} more links: Centre here to see them.` : ""}</p>}
    </>
  ) : (
    <div className="flex items-center gap-2">
      <SidePanelToggle page="bot-map" />
      <p className="text-meta text-muted">Choose a node to see what it is.</p>
    </div>
  );
}

/** The map's ghost while it's drawn: its centre and a ring of nodes
 * (x %, y %, width px). */
const MAP_GHOST: [number, number, number][] = [
  [50, 50, 120],
  [26, 28, 88],
  [74, 26, 96],
  [80, 62, 80],
  [50, 80, 104],
  [20, 66, 92],
];

export default function MemoryMap({ start, now }: { start: string; now: number }): JSX.Element {
  // The middle: where the screen asked to start, until the map moves it
  // (adjusted while rendering, no effect: a new start wins).
  const [focus, setFocus] = useState(start);
  const [startWas, setStartWas] = useState(start);
  if (start !== startWas) {
    setStartWas(start);
    setFocus(start);
  }
  const [hops, setHops] = useState<"1" | "2" | "3">("2");
  const asked = `${hops}:${focus}`;
  const [read, setRead] = useState<{ asked: string; map: BotMemoryMapInfo } | null>(null);
  const [picked, setPicked] = useState<string | null>(null);
  const [width, setWidth] = useState(800);
  const box = useRef<HTMLElement | null>(null);
  const drag = useRef<{ x: number; y: number; view: View } | null>(null);
  const [own, side] = useSideColumn("bot-map", SIDE_FROM);
  useEffect(() => {
    let live = true;
    void worldNeighbourhood(focus, Number(hops), PER_HOP).then((m) => {
      if (!live) return;
      setRead({ asked: `${hops}:${focus}`, map: m });
      setPicked(m.focus || null);
    });
    return () => {
      live = false;
    };
  }, [focus, hops]);
  useEffect(() => {
    const el = box.current;
    const seen = el && typeof ResizeObserver !== "undefined" ? new ResizeObserver(([entry]) => entry && setWidth(entry.contentRect.width)) : null;
    if (el) seen?.observe(el);
    return () => seen?.disconnect();
  }, []);
  const map = read?.asked === asked ? read.map : null;
  const points = useMemo(() => (map ? placeNodes(map) : new Map<string, { x: number; y: number }>()), [map]);
  // The fitted view, until the user zooms or pans (kept for that fit).
  const fitted = useMemo(() => fitMap(points.values(), width, HEIGHT), [points, width]);
  const [moved, setMoved] = useState<{ fitted: View; view: View } | null>(null);
  const v = moved?.fitted === fitted ? moved.view : fitted;
  const setView = (view: View) => setMoved({ fitted, view });
  const zoom = (factor: number) => setView(zoomAt(v, factor, { x: width / 2, y: HEIGHT / 2 }));
  const onWheel = (e: WheelEvent<HTMLElement>) => {
    const rect = e.currentTarget.getBoundingClientRect();
    setView(zoomAt(v, e.deltaY < 0 ? 1.1 : 1 / 1.1, { x: e.clientX - rect.left, y: e.clientY - rect.top }));
  };
  const onDown = (e: PointerEvent<HTMLElement>) => {
    if (e.target instanceof Element && e.target.closest("button")) return;
    drag.current = { x: e.clientX, y: e.clientY, view: v };
    e.currentTarget.setPointerCapture?.(e.pointerId);
  };
  const onMove = (e: PointerEvent<HTMLElement>) => {
    const d = drag.current;
    if (d) setView({ ...d.view, x: d.view.x + e.clientX - d.x, y: d.view.y + e.clientY - d.y });
  };
  const onNodeKey = (e: KeyboardEvent<HTMLButtonElement>, key: string) => {
    if (isArrow(e.key)) {
      e.preventDefault();
      const next = neighbour(points, key, e.key);
      if (next) box.current?.querySelector<HTMLButtonElement>(`[data-map-node="${CSS.escape(next)}"]`)?.focus();
    } else if (e.key === "+" || e.key === "=") zoom(1.2);
    else if (e.key === "-") zoom(1 / 1.2);
  };
  const chosen = map?.nodes.find((n) => n.key === picked) ?? null;
  const chosenNode = <ChosenNode chosen={chosen} focus={map?.focus} now={now} onFocus={setFocus} />;
  return (
    <div className="flex flex-col gap-3" data-testid="bot-memory-map">
      <div className="flex flex-wrap items-center gap-2.5">
        <Segmented label="Steps out from the middle" value={hops} onChange={setHops} segments={[{ value: "1", label: "1 step" }, { value: "2", label: "2 steps" }, { value: "3", label: "3 steps" }]} />
        <ul className="flex flex-wrap items-center gap-3 text-label text-muted" aria-label="What the colours mean">
          {FAMILIES.map((f) => (
            <li key={f.family} className="flex items-center gap-1.5">
              <span className="size-2 rounded-full" style={{ background: FAMILY_HUE[f.family] }} aria-hidden="true" />
              {f.words}
            </li>
          ))}
        </ul>
        <span className="grow" />
        <Find onPick={setFocus} />
      </div>
      <div ref={own} className={"relative grid " + (side.collapsed ? "grid-cols-[minmax(0,1fr)_auto] gap-x-3" : "grid-cols-[minmax(0,1fr)_360px] gap-4")} data-testid="bot-map-columns" data-side={side.collapsed ? "collapsed" : "shown"}>
        <figure
          ref={box}
          className="relative m-0 cursor-grab touch-none overflow-hidden rounded-[14px] bg-surface select-none inset-ring-1 inset-ring-hairline/75 active:cursor-grabbing"
          style={{ height: HEIGHT }}
          aria-label={map && map.nodes.length > 0 ? `Map around ${map.nodes[0]?.name ?? ""}: ${map.nodes.length} nodes. The list holds the same items.` : "Map"}
          onWheel={onWheel}
          onPointerDown={onDown}
          onPointerMove={onMove}
          onPointerUp={() => (drag.current = null)}
        >
          {map === null ? (
            // The map as it lands: a few nodes round the centre, joined.
            <output className="absolute inset-0" aria-label="Drawing the map" aria-busy="true" data-testid="memory-map-skeleton">
              <span className="sr-only">Drawing the map</span>
              {MAP_GHOST.map(([x, y, w], at) => (
                <Bone key={at} className="absolute h-7 rounded-full" style={{ left: `${x}%`, top: `${y}%`, width: w, transform: "translate(-50%, -50%)" }} />
              ))}
            </output>
          ) : !map.ready ? (
            <p className="p-5 text-meta text-muted">Bot is still building its map after start. The list shows everything meanwhile.</p>
          ) : map.nodes.length === 0 ? (
            <p className="p-5 text-meta text-muted">{MEMORY.empty}</p>
          ) : (
            <>
              <svg width="100%" height={HEIGHT} className="absolute inset-0" aria-hidden="true">
                <g transform={`translate(${v.x} ${v.y}) scale(${v.scale})`}>
                  {map.edges.map((e) => {
                    const a = points.get(e.from);
                    const b = points.get(e.to);
                    if (!a || !b) return null;
                    return (
                      <g key={`${e.from}>${e.kind}>${e.to}`}>
                        <line x1={a.x} y1={a.y} x2={b.x} y2={b.y} stroke="var(--color-border-subtle)" strokeWidth={1.5} />
                        <text x={(a.x + b.x) / 2} y={(a.y + b.y) / 2 - 5} textAnchor="middle" fontSize={12} fill="var(--color-muted)">
                          {e.words}
                        </text>
                      </g>
                    );
                  })}
                </g>
              </svg>
              <div className="absolute top-0 left-0 origin-top-left" style={{ transform: `translate(${v.x}px, ${v.y}px) scale(${v.scale})` }}>
                {map.nodes.map((n) => {
                  const p = points.get(n.key);
                  if (!p) return null;
                  const family = familyOf(n.kind);
                  const on = n.key === picked;
                  return (
                    <button
                      key={n.key}
                      type="button"
                      data-map-node={n.key}
                      aria-pressed={on}
                      aria-keyshortcuts="Enter ArrowUp ArrowDown ArrowLeft ArrowRight + -"
                      aria-label={`${kindWord(n.kind)} ${n.name}${n.more > 0 ? `, ${n.more} more links` : ""}`}
                      title={n.name}
                      onClick={() => {
                        setPicked(n.key);
                        // Too narrow for the column: it floats, so the choice is seen.
                        revealSide("bot-map");
                      }}
                      onDoubleClick={() => setFocus(n.key)}
                      onKeyDown={(e) => onNodeKey(e, n.key)}
                      className={"absolute flex items-center gap-2 rounded-[10px] px-2.5 text-label text-ink outline-none focus-visible:ring-2 focus-visible:ring-accent/60" + (n.away ? " opacity-60" : "")}
                      style={{ left: p.x - BOX_W / 2, top: p.y - BOX_H / 2, width: BOX_W, height: BOX_H, background: on ? "var(--color-selected)" : familyFill(family) }}
                    >
                      <span className="size-2 shrink-0 rounded-full" style={{ background: FAMILY_HUE[family] }} aria-hidden="true" />
                      <span className="min-w-0 truncate">{fitName(n.name)}</span>
                      {n.more > 0 && <span className="ml-auto text-muted" aria-hidden="true">+{n.more}</span>}
                    </button>
                  );
                })}
              </div>
            </>
          )}
          <CanvasToolbar scale={v.scale} onZoom={zoom} onFit={() => setMoved(null)} label="Map view" atFull="" />
        </figure>
        {side.collapsed ? (
          <div className="flex" style={{ height: HEIGHT }}>
            <SideEdge page="bot-map" label={SIDE_LABEL} />
          </div>
        ) : (
          <aside id={SIDE_PANEL_ID("bot-map")} className="flex min-h-0 flex-col gap-2.5 rounded-[14px] bg-surface p-3.5 inset-ring-1 inset-ring-hairline/75" aria-label={SIDE_LABEL} data-side-panel="bot-map" data-testid="bot-map-side">
            {chosenNode}
          </aside>
        )}
        {side.collapsed && side.narrow && side.open && (
          <SideFloat page="bot-map" label={SIDE_LABEL} className="right-[52px]">
            <div className="flex flex-col gap-2.5 px-2">{chosenNode}</div>
          </SideFloat>
        )}
      </div>
    </div>
  );
}
