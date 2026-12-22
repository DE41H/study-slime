import { useCallback } from "react";
import type { Note } from "./library";
import { useStudy } from "./useStudy";

export function MarkKnown({ note }: { note: Note }) {
  const { dispatch } = useStudy();
  const markKnown = useCallback(() => {
    dispatch({ type: "markKnown", noteId: note.id });
  }, [dispatch, note.id]);

  return note.mastery === "known" ? (
    <small>Known</small>
  ) : (
    <button type="button" onClick={markKnown}>
      Mark as known
    </button>
  );
}
