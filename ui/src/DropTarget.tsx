import { type DragEvent, useCallback, useState } from "react";
import { Icon } from "./Icon";

interface DropTargetProps {
  name: string;
  subjectId: number | null;
  onMove: (subjectId: number | null) => void;
}

export function DropTarget({ name, subjectId, onMove }: DropTargetProps) {
  const [isOver, setIsOver] = useState(false);
  const enter = useCallback((event: DragEvent) => {
    event.preventDefault();
    event.dataTransfer.dropEffect = "move";
    setIsOver(true);
  }, []);
  const leave = useCallback(() => {
    setIsOver(false);
  }, []);
  const drop = useCallback(
    (event: DragEvent) => {
      event.preventDefault();
      onMove(subjectId);
    },
    [onMove, subjectId],
  );

  return (
    <li>
      <button
        type="button"
        className="row"
        data-over={isOver}
        onDragEnter={enter}
        onDragOver={enter}
        onDragLeave={leave}
        onDrop={drop}
      >
        <Icon name={subjectId === null ? "chat" : "book"} />
        {name}
      </button>
    </li>
  );
}
