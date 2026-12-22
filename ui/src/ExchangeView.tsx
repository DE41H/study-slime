import { useEffect, useRef } from "react";
import { Icon } from "./Icon";
import { type Exchange, itemById } from "./library";
import { MarkKnown } from "./MarkKnown";
import { Markdown } from "./Markdown";
import { PageLink } from "./PageLink";
import { SubjectLink } from "./SubjectLink";
import { useStudy } from "./useStudy";

function TaughtNote({ noteId }: { noteId: string }) {
  const note = itemById(useStudy().state.notes, noteId);

  return (
    <div className="taught">
      <PageLink to="note" id={noteId} className="note-button">
        <Icon name="note" />
        {note.name}
      </PageLink>
      <MarkKnown note={note} />
    </div>
  );
}

export function ExchangeView({ exchange }: { exchange: Exchange }) {
  const article = useRef<HTMLElement>(null);
  useEffect(() => {
    article.current?.scrollIntoView();
  }, []);

  return (
    <article className="exchange" ref={article}>
      <p className="question">{exchange.question}</p>
      <Markdown text={exchange.answer} />
      {exchange.noteId !== undefined && <TaughtNote noteId={exchange.noteId} />}
      {/* TEMPORARY, for display only: show just the agent's name when agents answer. */}
      <small>
        Sample reply from {exchange.agentName}
        {exchange.addedToSubjectId !== undefined && (
          <>
            , added to <SubjectLink subjectId={exchange.addedToSubjectId} />
          </>
        )}
      </small>
    </article>
  );
}
