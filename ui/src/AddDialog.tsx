import { type ReactNode, useCallback, useRef, useState } from "react";
import { AddForm } from "./AddForm";
import { Icon } from "./Icon";

interface AddDialogProps {
  label: string;
  busyLabel: string;
  onAdd: (fields: FormData) => Promise<void>;
  children: ReactNode;
}

export function AddDialog({ label, busyLabel, onAdd, children }: AddDialogProps) {
  const dialog = useRef<HTMLDialogElement>(null);
  const [timesOpened, setTimesOpened] = useState(0);
  const open = useCallback(() => {
    setTimesOpened((times) => times + 1);
    dialog.current?.showModal();
  }, []);
  const close = useCallback(() => {
    dialog.current?.close();
  }, []);

  return (
    <>
      <button type="button" className="icon-button" aria-label={label} title={label} onClick={open}>
        <Icon name="plus" />
      </button>
      <dialog ref={dialog} aria-label={label}>
        <AddForm
          key={timesOpened}
          label={label}
          busyLabel={busyLabel}
          onAdd={onAdd}
          onClose={close}
        >
          {children}
        </AddForm>
      </dialog>
    </>
  );
}
