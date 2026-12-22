import { ChatHistory } from "./ChatHistory";
import { Composer } from "./Composer";
import { ExchangeView } from "./ExchangeView";
import { openSession, openSubjectId } from "./study";
import { SubjectLink } from "./SubjectLink";
import { useStudy } from "./useStudy";

export function ChatPage() {
  const { state } = useStudy();
  const session = openSession(state);
  const subjectId = openSubjectId(state);

  return (
    <main className="chat">
      <div className="conversation" data-started={session !== undefined}>
        {subjectId !== null && <SubjectLink subjectId={subjectId} />}
        <h1>{session?.name ?? "What would you like to learn?"}</h1>
        {session?.exchanges.map((exchange) => (
          <ExchangeView key={exchange.id} exchange={exchange} />
        ))}
        <Composer />
      </div>
      <ChatHistory />
    </main>
  );
}
