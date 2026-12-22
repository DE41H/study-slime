// TEMPORARY, for display only: canned replies standing in for a real agent.
// Delete this file once chat messages are sent to the agent the student added.
import type { Agent, Note, Subject } from "../library";
import { temporaryLessons } from "./subjects";

export interface AgentReply {
  answer: string;
  note?: Note;
}

function plainWords(text: string): string {
  const words = text.toLowerCase().match(/[\p{L}\p{N}]+/gu) ?? [];
  const singular = words.map((word) => word.replace(/s$/u, "")).filter(Boolean);
  return ` ${singular.join(" ")} `;
}

function mentions(question: string, name: string): boolean {
  return plainWords(question).includes(plainWords(name));
}

export function temporaryAgent(agents: Agent[]): Agent | undefined {
  return agents[0];
}

export function temporarySubjectFor(
  subjects: Subject[],
  notes: Note[],
  question: string,
): string | undefined {
  return (
    subjects.find(({ name }) => mentions(question, name))?.id ??
    [...notes, ...temporaryLessons].find(({ name }) => mentions(question, name))?.subjectId
  );
}

export function temporaryReply(
  notes: Note[],
  subjectId: string | undefined,
  question: string,
): AgentReply {
  const written = notes.filter((note) => note.subjectId === subjectId);
  const upcoming = temporaryLessons.filter(
    (lesson) =>
      lesson.subjectId === subjectId && !written.some(({ id }) => id === lesson.id),
  );
  const note =
    [...written, ...upcoming].find(({ name }) => mentions(question, name)) ?? upcoming[0];
  if (!note) {
    return { answer: "Your agent’s answer will appear here." };
  }
  const [summary = "", points = ""] = note.text.split(/\n\n## .+\n\n/u);
  return { answer: `${summary}\n\n${points}`, note };
}
