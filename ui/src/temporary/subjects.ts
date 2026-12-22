// TEMPORARY, for display only: made-up subjects, notes, resources, sessions and progress.
// Delete this file and subjects.json once they are read from the database.
import type { Note, Resource, Session, Subject } from "../library";
import sample from "./subjects.json";

const known = new Set(sample.knownNoteIds);

export const temporarySubjects: Subject[] = sample.subjects;

export const temporaryNotes: Note[] = sample.notes.map((note) => ({
  ...note,
  mastery: known.has(note.id) ? "known" : "learning",
}));

export const temporaryLessons: Note[] = sample.lessons.map((note) => ({
  ...note,
  mastery: "learning",
}));

export const temporaryResources: Resource[] = sample.resources;

export const temporarySessions: Session[] = sample.sessions;
