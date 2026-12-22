export type Mastery = "learning" | "known";

export interface Subject {
  id: string;
  name: string;
}

export interface Note {
  id: string;
  subjectId: string;
  name: string;
  text: string;
  mastery: Mastery;
}

export interface Resource {
  id: string;
  subjectId: string;
  name: string;
  addedBy: string;
  file?: File;
}

export interface Exchange {
  id: string;
  question: string;
  agentName: string;
  answer: string;
  noteId?: string | undefined;
  addedToSubjectId?: string | undefined;
}

export interface Session {
  id: string;
  subjectId?: string | undefined;
  name: string;
  exchanges: Exchange[];
}

export interface Agent {
  id: string;
  name: string;
  apiKey?: string;
}

export function itemById<Item extends { id: string }>(
  items: Item[],
  id: string | undefined,
): Item {
  const item = items.find((candidate) => candidate.id === id);
  if (!item) {
    throw new Error(`Nothing has the id ${id}`);
  }
  return item;
}

export function noteNamed(notes: Note[], name: string): Note | undefined {
  return notes.find((note) => note.name === name);
}

export function linkedNoteIds(note: Note, notes: Note[]): string[] {
  const names = [...note.text.matchAll(/\[\[(.+?)\]\]/gu)].map(([, name = ""]) => name);
  const ids = names.flatMap((name) => noteNamed(notes, name)?.id ?? []);
  return [...new Set(ids)].filter((id) => id !== note.id);
}
