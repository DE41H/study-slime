import { useCallback } from "react";
import type { Note } from "./library";
import { useStudy } from "./useStudy";

export function MarkKnown({ note }: { note: Note }) {
  const { actions } = useStudy();
  const markKnown = useCallback(() => {
    void actions.markKnown(note.id);
  }, [actions, note.id]);

  return note.mastery === "known" ? (
    <small>Known</small>
  ) : (
    <button type="button" onClick={markKnown}>
      Mark as known
    </button>
  );
}
