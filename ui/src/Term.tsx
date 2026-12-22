import { useCallback } from "react";
import { useAsk } from "./useAsk";

export function Term({ name }: { name: string }) {
  const { ask, canAsk } = useAsk();
  const askAbout = useCallback(() => {
    void ask(`What’s this? “${name}”`);
  }, [ask, name]);

  return (
    <button
      type="button"
      className="term"
      aria-label={`${name}: What’s this?`}
      disabled={!canAsk}
      onClick={askAbout}
    >
      {name}
      <small>What’s this?</small>
    </button>
  );
}
