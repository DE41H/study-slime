import { useCallback, useState } from "react";
import { GraphMotion } from "./GraphMotion";
import type { Note } from "./library";
import type { Link } from "./physics";

export function useGraphMotion(notes: Note[], links: Link[]) {
  const [motion, setMotion] = useState<GraphMotion>();
  const shape = {
    nodes: notes.map(({ id, subjectId }) => ({ id, group: subjectId })),
    links,
  };
  const [shown, setShown] = useState(shape);
  if (JSON.stringify(shape) !== JSON.stringify(shown)) {
    setShown(shape);
  }
  const start = useCallback(
    (svg: SVGSVGElement | null) => {
      const started = svg ? new GraphMotion(svg, shown.nodes, shown.links) : undefined;
      setMotion(started);
      return () => {
        started?.stop();
      };
    },
    [shown],
  );

  return { motion, start };
}
