import { useCallback } from "react";
import { Icon } from "./Icon";
import type { Preparation, Resource } from "./library";
import { PageLink } from "./PageLink";
import { useStudy } from "./useStudy";

function progressOf(preparation: Preparation | undefined, pages: number): string {
  if (!preparation) {
    return "No notes have been made from this file yet.";
  }
  const { state, pagesDone, problem } = preparation;
  const done = `${pagesDone} of ${pages} ${pages === 1 ? "page" : "pages"} done.`;
  if (state === "wanted") {
    return problem === null
      ? `Making notes. ${done}`
      : `Waiting to carry on. ${done} ${problem}`;
  }
  return problem === null ? `Paused. ${done}` : `Stopped. ${done} ${problem}`;
}

export function ResourceNotes({ resource: { id, pages } }: { resource: Resource }) {
  const { state, actions } = useStudy();
  const preparation = state.preparations.find(({ resourceId }) => resourceId === id);
  const isMaking = preparation?.state === "wanted";
  const noteIds = new Set(
    state.noteResources
      .filter(({ resourceId }) => resourceId === id)
      .map(({ noteId }) => noteId),
  );
  const notes = state.notes.filter((note) => noteIds.has(note.id));
  const toggle = useCallback(() => {
    void (isMaking ? actions.pauseNotes(id) : actions.makeNotes(id));
  }, [actions, id, isMaking]);

  if (pages === null || pages === 0) {
    return null;
  }
  return (
    <section className="resource-notes">
      {preparation?.state !== "ready" && (
        <p>
          <output>{progressOf(preparation, pages)}</output>
          <button type="button" disabled={state.agents.length === 0} onClick={toggle}>
            {isMaking ? "Pause" : "Make notes"}
          </button>
        </p>
      )}
      {preparation === undefined && state.agents.length === 0 && (
        <p>Add an AI provider in Settings first.</p>
      )}
      {notes.length > 0 && (
        <details>
          <summary>Notes from this file ({notes.length})</summary>
          <ul>
            {notes.map((note) => (
              <li key={note.id}>
                <PageLink to="note" id={note.id} className="row">
                  <Icon name="note" />
                  {note.name}
                </PageLink>
              </li>
            ))}
          </ul>
        </details>
      )}
    </section>
  );
}
