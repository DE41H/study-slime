import { type ChangeEvent, useCallback, useState } from "react";
import { itemById } from "./library";
import { MarkKnown } from "./MarkKnown";
import { Markdown } from "./Markdown";
import { SubjectLink } from "./SubjectLink";
import { useStudy } from "./useStudy";

export function NotePage() {
  const { state, dispatch } = useStudy();
  const note = itemById(state.notes, state.page.id);
  const [isEditing, setIsEditing] = useState(note.text === "");
  const toggleEditing = useCallback(() => {
    setIsEditing((wasEditing) => !wasEditing);
  }, []);
  const edit = useCallback(
    ({ target }: ChangeEvent<HTMLTextAreaElement>) => {
      dispatch({ type: "editNote", noteId: note.id, text: target.value });
    },
    [dispatch, note.id],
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
