import { useCallback, useEffect, useRef } from "react";
import { Icon } from "./Icon";
import { type Exchange, isWaiting } from "./library";
import { MarkKnown } from "./MarkKnown";
import { Markdown } from "./Markdown";
import { PageLink } from "./PageLink";
import { openSession } from "./study";
import { SubjectLink } from "./SubjectLink";
import { SuggestionView } from "./SuggestionView";
import { useStudy } from "./useStudy";

function TaughtNote({ noteId }: { noteId: number }) {
  const note = useStudy().state.notes.find(({ id }) => id === noteId);

  return (
    note && (
      <div className="taught">
        <PageLink to="note" id={noteId} className="note-button">
          <Icon name="note" />
          {note.name}
        </PageLink>
        <MarkKnown note={note} />
      </div>
    )
  );
}

function FailedReply({ exchangeId, error }: { exchangeId: number; error: string }) {
  const { state, actions } = useStudy();
  const session = openSession(state);
  const retry = useCallback(() => {
    void actions.retry(exchangeId);
  }, [actions, exchangeId]);

  return (
    <div className="failed">
      <p>{error}</p>
      <button
        type="button"
        disabled={state.agents.length === 0 || (session && isWaiting(session))}
        onClick={retry}
      >
        Try again
      </button>
    </div>
  );
}

function Reply({ exchange }: { exchange: Exchange }) {
  const { id, answer, error } = exchange;
  if (answer !== null) {
    return <Markdown text={answer} />;
  }
  return error === null ? (
    <p className="empty">Thinking…</p>
  ) : (
    <FailedReply exchangeId={id} error={error} />
  );
}

export function ExchangeView({ exchange }: { exchange: Exchange }) {
  const { suggestions } = useStudy().state;
  const { question, answer, agentName, noteId, addedToSubjectId } = exchange;
  const article = useRef<HTMLElement>(null);
  useEffect(() => {
    article.current?.scrollIntoView({ block: answer === null ? "center" : "start" });
  }, [answer]);

  return (
    <article className="exchange" ref={article}>
      <p className="question">{question}</p>
      <div className="reply" aria-live="polite">
        <Reply exchange={exchange} />
      </div>
      {noteId !== null && <TaughtNote noteId={noteId} />}
      {suggestions
        .filter(({ exchangeId }) => exchangeId === exchange.id)
        .map((suggestion) => (
          <SuggestionView key={suggestion.id} suggestion={suggestion} />
        ))}
      {agentName !== null && (
        <small>
          {agentName}
          {addedToSubjectId !== null && (
            <>
              , added to <SubjectLink subjectId={addedToSubjectId} />
            </>
          )}
        </small>
      )}
    </article>
  );
}
