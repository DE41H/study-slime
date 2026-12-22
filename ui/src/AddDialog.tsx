import { type ReactNode, type SubmitEvent, useCallback, useRef, useState } from "react";
import { Icon } from "./Icon";

interface AddDialogProps {
  label: string;
  onAdd: (fields: FormData) => void;
  children: ReactNode;
}

export function AddDialog({ label, onAdd, children }: AddDialogProps) {
  const dialog = useRef<HTMLDialogElement>(null);
  const [timesOpened, setTimesOpened] = useState(0);
  const open = useCallback(() => {
    setTimesOpened((times) => times + 1);
    dialog.current?.showModal();
  }, []);
  const close = useCallback(() => {
    dialog.current?.close();
  }, []);
  const add = useCallback(
    (event: SubmitEvent<HTMLFormElement>) => {
      event.preventDefault();
      const fields = new FormData(event.currentTarget);
      close();
      onAdd(fields);
    },
    [close, onAdd],
  );

  return (
    <>
      <button type="button" className="icon-button" aria-label={label} title={label} onClick={open}>
        <Icon name="plus" />
      </button>
      <dialog ref={dialog} aria-label={label}>
        <form key={timesOpened} onSubmit={add}>
          <h2>{label}</h2>
          {children}
          <div className="actions">
            <button type="button" onClick={close}>
              Cancel
            </button>
            <button type="submit" className="primary">
              Add
            </button>
          </div>
        </form>
      </dialog>
    </>
  );
}
