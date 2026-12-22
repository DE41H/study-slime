import { PageLink } from "./PageLink";
import { useStudy } from "./useStudy";

export function ChatHistory() {
  const { page, sessions, subjects } = useStudy().state;

  return (
    <aside className="history">
      <h2>Chats</h2>
      {sessions.length === 0 && <p className="empty">No chats yet.</p>}
      <ul>
        {sessions.map(({ id, name, subjectId }) => (
          <li key={id}>
            <PageLink to="session" id={id} className="row" isCurrent={id === page.id}>
              <span title={name}>
                {name}
                <small>
                  {subjects.find((subject) => subject.id === subjectId)?.name ?? "General"}
                </small>
              </span>
            </PageLink>
          </li>
        ))}
      </ul>
    </aside>
  );
}
