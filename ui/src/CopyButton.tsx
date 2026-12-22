import { useCallback, useState } from "react";
import { messageOf } from "./backend";
import { withoutStudyMarks } from "./studyMarks";
import { useStudy } from "./useStudy";

const copiedTime = 2000;

export function CopyButton({ text }: { text: string }) {
  const { actions } = useStudy();
  const [isCopied, setIsCopied] = useState(false);
  const copy = useCallback(async () => {
    try {
      await navigator.clipboard.writeText(withoutStudyMarks(text));
      setIsCopied(true);
      setTimeout(() => {
        setIsCopied(false);
      }, copiedTime);
    } catch (error) {
      actions.report(`That couldn’t be copied. ${messageOf(error)}`);
    }
  }, [actions, text]);
  const start = useCallback(() => {
    void copy();
  }, [copy]);

  return (
    <button type="button" className="copy" onClick={start}>
      {isCopied ? "Copied" : "Copy"}
    </button>
  );
}
