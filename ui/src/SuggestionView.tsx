import { useCallback, useState } from "react";
import type { Suggestion } from "./library";
import { useStudy } from "./useStudy";

export function SuggestionView({ suggestion }: { suggestion: Suggestion }) {
  const { actions } = useStudy();
  const [isAdding, setIsAdding] = useState(false);
  const add = useCallback(async () => {
    setIsAdding(true);
    await actions.addSuggestion(suggestion.id);
    setIsAdding(false);
  }, [actions, suggestion.id]);
  const start = useCallback(() => {
    void add();
  }, [add]);

  return (
    <div className="suggestion">
      <span>
        {suggestion.name}
        <small>{suggestion.url}</small>
      </span>
      <button type="button" disabled={isAdding} onClick={start}>
        {isAdding ? "Downloading…" : "Download and add"}
      </button>
    </div>
  );
}
