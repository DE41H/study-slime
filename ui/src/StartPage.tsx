import { useCallback } from "react";
import { useStudy } from "./useStudy";

export function StartPage() {
  const { state, dispatch, actions } = useStudy();
  const retry = useCallback(() => {
    dispatch({ type: "report", problem: undefined });
    void actions.reload();
  }, [dispatch, actions]);

  return (
    <main className="page">
      {state.problem === undefined ? (
        <output className="empty">Loading…</output>
      ) : (
        <>
          <h1>Your library could not be opened</h1>
          <p role="alert">{state.problem}</p>
          <div>
            <button type="button" className="primary" onClick={retry}>
              Try again
            </button>
          </div>
        </>
      )}
    </main>
  );
}
