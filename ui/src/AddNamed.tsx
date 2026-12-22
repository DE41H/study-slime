import { useCallback } from "react";
import { AddDialog } from "./AddDialog";

interface AddNamedProps {
  label: string;
  onAdd: (name: string) => Promise<void>;
}

export function AddNamed({ label, onAdd }: AddNamedProps) {
  const add = useCallback(
    async (fields: FormData) => {
      const name = fields.get("name");
      if (typeof name !== "string" || name.trim() === "") {
        throw new Error("Enter a name.");
      }
      await onAdd(name.trim());
    },
    [onAdd],
  );

  return (
    <AddDialog label={label} busyLabel="Adding…" onAdd={add}>
      <label>
        Name
        <input type="text" name="name" autoComplete="off" required />
      </label>
    </AddDialog>
  );
}
