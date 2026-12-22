import { useCallback, useState } from "react";
import { isWaiting } from "./library";
import { openSession, openSubjectId } from "./study";
import { useStudy } from "./useStudy";

export function useAsk() {
  const { state, actions } = useStudy();
  const [isAsking, setIsAsking] = useState(false);
  const session = openSession(state);
  const sessionId = session?.id ?? null;
  const subjectId = openSubjectId(state);
  const canAsk =
    state.agents.length > 0 && !isAsking && !(session !== undefined && isWaiting(session));
  const ask = useCallback(
    async (question: string) => {
      setIsAsking(true);
      const isAsked = await actions.ask(sessionId, subjectId, question);
      setIsAsking(false);
      return isAsked;
    },
    [actions, sessionId, subjectId],
  );

  return { ask, canAsk };
}
