import { type DragEvent, useCallback, useState } from "react";
import { DropTarget } from "./DropTarget";
import type { Session } from "./library";
import { PageLink } from "./PageLink";
import { useStudy } from "./useStudy";

interface ChatRowProps {
  session: Session;
  onDrag: (sessionId: number | null) => void;
}

function ChatRow({ session, onDrag }: ChatRowProps) {
  const { page, subjects } = useStudy().state;
  const { id, name, subjectId } = session;
  const start = useCallback(
    ({ dataTransfer }: DragEvent) => {
      dataTransfer.effectAllowed = "move";
      dataTransfer.setData("text/plain", name);
      setTimeout(() => {
        onDrag(id);
      });
    },
    [id, name, onDrag],
  );
  const end = useCallback(() => {
    onDrag(null);
  }, [onDrag]);

  return (
    <li>
      <PageLink
        to="session"
        id={id}
        className="row"
        isCurrent={page.name === "session" && id === page.id}
        draggable
        onDragStart={start}
        onDragEnd={end}
      >
        <span title={name}>
          {name}
          <small>
            {subjects.find((subject) => subject.id === subjectId)?.name ?? "General"}
          </small>
        </span>
      </PageLink>
    </li>
  );
}

export function ChatHistory() {
  const { state, actions } = useStudy();
  const { sessions, subjects } = state;
  const [draggedId, setDraggedId] = useState<number | null>(null);
  const move = useCallback(
    (subjectId: number | null) => {
      if (draggedId !== null) {
        void actions.moveSession(draggedId, subjectId);
      }
      setDraggedId(null);
    },
    [actions, draggedId],
  );

  return (
    <aside className="history">
      <h2>Chats</h2>
      {sessions.length === 0 && <p className="empty">No chats yet.</p>}
      {draggedId !== null && (
        <ul className="drop-targets">
          {subjects.map(({ id, name }) => (
            <DropTarget key={id} name={name} subjectId={id} onMove={move} />
          ))}
          <DropTarget name="General" subjectId={null} onMove={move} />
        </ul>
      )}
      <ul>
        {sessions.map((session) => (
          <ChatRow key={session.id} session={session} onDrag={setDraggedId} />
        ))}
      </ul>
    </aside>
  );
}
