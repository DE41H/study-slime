import { useCallback } from "react";
import { AddDialog } from "./AddDialog";

interface AddNamedProps {
  label: string;
  onAdd: (name: string) => void;
}

export function AddNamed({ label, onAdd }: AddNamedProps) {
  const add = useCallback(
    (fields: FormData) => {
      const name = fields.get("name");
      if (typeof name === "string" && name.trim() !== "") {
        onAdd(name.trim());
      }
    },
    [onAdd],
  );

  return (
    <AddDialog label={label} onAdd={add}>
      <label>
        Name
        <input type="text" name="name" autoComplete="off" required />
      </label>
    </AddDialog>
  );
}
