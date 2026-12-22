import { useCallback } from "react";
import { Icon } from "./Icon";
import { useStudy } from "./useStudy";

export function Problem() {
  const { state, dispatch } = useStudy();
  const dismiss = useCallback(() => {
    dispatch({ type: "report", problem: undefined });
  }, [dispatch]);

  return (
    <div className="problem" role="alert">
      {state.isLoaded && state.problem !== undefined && (
        <>
          <p>{state.problem}</p>
          <button
            type="button"
            className="icon-button"
            aria-label="Dismiss"
            title="Dismiss"
            onClick={dismiss}
          >
            <Icon name="cross" />
          </button>
        </>
      )}
    </div>
  );
}
