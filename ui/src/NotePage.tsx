import { type ChangeEvent, useCallback, useEffect, useState } from "react";
import { itemById } from "./library";
import { MarkKnown } from "./MarkKnown";
import { Markdown } from "./Markdown";
import { NoteSources } from "./NoteSources";
import { SubjectLink } from "./SubjectLink";
import { useStudy } from "./useStudy";

export function NotePage() {
  const { state, actions } = useStudy();
  const note = itemById(state.notes, state.page.id);
  const [isEditing, setIsEditing] = useState(note.text === "");
  const toggleEditing = useCallback(() => {
    setIsEditing((wasEditing) => !wasEditing);
    void actions.saveNotes();
  }, [actions]);
  const edit = useCallback(
    ({ target }: ChangeEvent<HTMLTextAreaElement>) => {
      actions.editNote(note, target.value);
    },
    [actions, note],
  );
  useEffect(
    () => () => {
      void actions.saveNotes();
    },
    [actions],
  );

  return (
    <main className="page">
      <SubjectLink subjectId={note.subjectId} />
      <header>
        <h1>{note.name}</h1>
        <MarkKnown note={note} />
        <button type="button" onClick={toggleEditing}>
          {isEditing ? "Done" : "Edit"}
        </button>
      </header>
      <NoteSources noteId={note.id} />
      {isEditing ? (
        <textarea
          aria-label={note.name}
          placeholder="Write a note. Link to another with [[its name]]."
          value={note.text}
          onChange={edit}
        />
      ) : (
        <Markdown text={note.text} />
      )}
    </main>
  );
}
