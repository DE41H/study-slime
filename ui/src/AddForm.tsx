import { type ReactNode, type SubmitEvent, useCallback, useState } from "react";
import { messageOf } from "./backend";
import { useStudy } from "./useStudy";

interface AddFormProps {
  label: string;
  busyLabel: string;
  onAdd: (fields: FormData) => Promise<void>;
  onClose: () => void;
  children: ReactNode;
}

export function AddForm({ label, busyLabel, onAdd, onClose, children }: AddFormProps) {
  const { actions } = useStudy();
  const [isBusy, setIsBusy] = useState(false);
  const [problem, setProblem] = useState("");
  const add = useCallback(
    async (form: HTMLFormElement) => {
      setIsBusy(true);
      setProblem("");
      try {
        await onAdd(new FormData(form));
        onClose();
      } catch (error) {
        if (form.closest("dialog")?.open === true) {
          setProblem(messageOf(error));
        } else {
          actions.report(messageOf(error));
        }
      }
      setIsBusy(false);
    },
    [actions, onAdd, onClose],
  );
  const submit = useCallback(
    (event: SubmitEvent<HTMLFormElement>) => {
      event.preventDefault();
      if (!isBusy) {
        void add(event.currentTarget);
      }
    },
    [add, isBusy],
  );

  return (
    <form onSubmit={submit}>
      <h2>{label}</h2>
      {children}
      <p role="alert">{problem}</p>
      <div className="actions">
        <button type="button" disabled={isBusy} onClick={onClose}>
          Cancel
        </button>
        <button type="submit" className="primary" disabled={isBusy}>
          {isBusy ? busyLabel : "Add"}
        </button>
      </div>
    </form>
  );
}
