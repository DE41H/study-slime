import { useCallback } from "react";
import { useAsk } from "./useAsk";

export function Term({ name }: { name: string }) {
  const { ask, canAsk } = useAsk();
  const askAbout = useCallback(() => {
    void ask(`Explain this: “${name}”`);
  }, [ask, name]);

  return (
    <button
      type="button"
      className="term"
      aria-label={`${name}: Explain this`}
      disabled={!canAsk}
      onClick={askAbout}
    >
      {name}
    </button>
  );
}
