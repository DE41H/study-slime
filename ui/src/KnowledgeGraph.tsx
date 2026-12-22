import { type MouseEvent, useCallback, useMemo, useState } from "react";
import { GraphMotion } from "./GraphMotion";
import { Icon } from "./Icon";
import { type Mastery, type Note, linkedNoteIds } from "./library";
import type { Link } from "./physics";
import { useStudy } from "./useStudy";

const legend: Record<Mastery, string> = {
  known: "Known",
  learning: "Learning",
};

interface GraphNodeProps {
  note: Note;
  linkCount: number;
  isActive: boolean;
  isDimmed: boolean;
  onActive: (noteId: string) => void;
}

function GraphNode({ note, linkCount, isActive, isDimmed, onActive }: GraphNodeProps) {
  const { dispatch } = useStudy();
  const radius = 4 + 2 * Math.sqrt(linkCount);
  const activate = useCallback(() => {
    onActive(note.id);
  }, [onActive, note.id]);
  const deactivate = useCallback(() => {
    onActive("");
  }, [onActive]);
  const open = useCallback(
    (event: MouseEvent) => {
      event.preventDefault();
      dispatch({ type: "open", page: { name: "note", id: note.id } });
    },
    [dispatch, note.id],
  );

  return (
    <a
      className="node"
      id={note.id}
      href={`#${note.id}`}
      aria-label={`${note.name}, ${legend[note.mastery]}`}
      data-mastery={note.mastery}
      data-active={isActive}
      data-dimmed={isDimmed}
      onPointerEnter={activate}
      onPointerLeave={deactivate}
      onFocus={activate}
      onBlur={deactivate}
      onClick={open}
    >
      <circle className="node-reach" r={radius + 8} />
      <circle className="node-dot" r={radius} />
      <text y={radius + 14}>{note.name}</text>
    </a>
  );
}

function GraphControls({ motion }: { motion: GraphMotion | undefined }) {
  const zoomIn = useCallback(() => {
    motion?.zoomBy(1.4);
  }, [motion]);
  const zoomOut = useCallback(() => {
    motion?.zoomBy(1 / 1.4);
  }, [motion]);
  const fit = useCallback(() => {
    motion?.fit();
  }, [motion]);

  return (
    <div className="graph-controls">
      <button type="button" className="icon-button" title="Zoom in" onClick={zoomIn}>
        <Icon name="plus" />
      </button>
      <button type="button" className="icon-button" title="Zoom out" onClick={zoomOut}>
        <Icon name="minus" />
      </button>
      <button type="button" className="icon-button" title="Fit to window" onClick={fit}>
        <Icon name="fit" />
      </button>
    </div>
  );
}

function Legend() {
  return (
    <p className="legend">
      {(["known", "learning"] as const).map((mastery) => (
        <span key={mastery} data-mastery={mastery}>
          <span className="dot" />
          {legend[mastery]}
        </span>
      ))}
    </p>
  );
}

function linksBetween(notes: Note[]): Link[] {
  return notes.flatMap((note) =>
    linkedNoteIds(note, notes).map((other): Link => [other, note.id]),
  );
}

export function KnowledgeGraph({ notes }: { notes: Note[] }) {
  const [activeId, setActiveId] = useState("");
  const [motion, setMotion] = useState<GraphMotion>();
  const links = useMemo(() => linksBetween(notes), [notes]);
  const start = useCallback(
    (svg: SVGSVGElement | null) => {
      const nodes = notes.map(({ id, subjectId }) => ({ id, group: subjectId }));
      const started = svg ? new GraphMotion(svg, nodes, links) : undefined;
      setMotion(started);
      return () => {
        started?.stop();
      };
    },
    [notes, links],
  );
  const linksOf = (id: string) =>
    links.filter(([from, to]) => from === id || to === id);
  const near = new Set([activeId, ...linksOf(activeId).flat()]);

  return (
    <div className="graph">
      <svg className="graph-canvas" ref={start}>
        <g data-view>
          {links.map(([from, to]) => (
            <line
              key={`${from} ${to}`}
              data-active={from === activeId || to === activeId}
              data-dimmed={activeId !== "" && from !== activeId && to !== activeId}
            />
          ))}
          {notes.map((note) => (
            <GraphNode
              key={note.id}
              note={note}
              linkCount={linksOf(note.id).length}
              isActive={note.id === activeId}
              isDimmed={activeId !== "" && !near.has(note.id)}
              onActive={setActiveId}
            />
          ))}
        </g>
      </svg>
      <Legend />
      <GraphControls motion={motion} />
    </div>
  );
}
