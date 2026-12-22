export type Mastery = "learning" | "known";

export interface Subject {
  id: number;
  name: string;
}

export interface Note {
  id: number;
  subjectId: number;
  name: string;
  text: string;
  mastery: Mastery;
}

export interface Resource {
  id: number;
  subjectId: number;
  name: string;
  mediaType: string;
  addedBy: "you" | "agent";
  reading: "waiting" | "read" | "unreadable";
  pages: number | null;
}

export interface NoteResource {
  noteId: number;
  resourceId: number;
}

export interface Preparation {
  resourceId: number;
  state: "wanted" | "paused" | "ready";
  pagesDone: number;
  overviewId: number | null;
  problem: string | null;
}

export interface WantedPicture {
  resourceId: number;
  firstPage: number;
  lastPage: number;
}

export type Picture = { image: string } | { problem: string };

export interface Exchange {
  id: number;
  question: string;
  agentName: string | null;
  answer: string | null;
  error: string | null;
  noteId: number | null;
  addedToSubjectId: number | null;
}

export interface Session {
  id: number;
  subjectId: number | null;
  name: string;
  exchanges: Exchange[];
}

export interface Suggestion {
  id: number;
  exchangeId: number;
  subjectId: number;
  name: string;
  url: string;
}

export interface FolderScan {
  subjects: { name: string; files: { path: string; shownPath: string }[] }[];
  filesSeen: number;
  unreadable: number;
}

export interface ChosenSubject {
  name: string;
  paths: string[];
}

export interface Agent {
  id: string;
  name: string;
  keyEnding: string | null;
}

export interface Provider {
  id: string;
  name: string;
  needsKey: boolean;
}

export interface Library {
  subjects: Subject[];
  notes: Note[];
  resources: Resource[];
  noteResources: NoteResource[];
  preparations: Preparation[];
  sessions: Session[];
  suggestions: Suggestion[];
  agents: Agent[];
  providers: Provider[];
}

export function itemById<Item extends { id: number }>(
  items: Item[],
  id: number | undefined,
): Item {
  const item = items.find((candidate) => candidate.id === id);
  if (!item) {
    throw new Error(`Nothing has the id ${id}`);
  }
  return item;
}

export function isWaiting({ exchanges }: Session): boolean {
  return exchanges.some(({ answer, error }) => answer === null && error === null);
}

export function noteNamed(
  notes: Note[],
  name: string,
  subjectId: number | null,
): Note | undefined {
  const named = notes.filter(
    (note) => note.name.toLowerCase() === name.trim().toLowerCase(),
  );
  return named.find((note) => note.subjectId === subjectId) ?? named[0];
}

export function linkedNoteIds(note: Note, notes: Note[]): number[] {
  const prose = note.text.replaceAll(/```[\s\S]*?```|`[^`\n]*`/gu, "");
  const ids = [...prose.matchAll(/\[\[(.+?)\]\]/gu)].flatMap(
    ([, name = ""]) => noteNamed(notes, name, note.subjectId)?.id ?? [],
  );
  return [...new Set(ids)].filter((id) => id !== note.id);
}
