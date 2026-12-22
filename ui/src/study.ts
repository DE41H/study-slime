import {
  type Agent,
  type Exchange,
  type Note,
  type Resource,
  type Session,
  type Subject,
  itemById,
} from "./library";
import { temporaryAgent, temporaryReply, temporarySubjectFor } from "./temporary/agent";
import {
  temporaryNotes,
  temporaryResources,
  temporarySessions,
  temporarySubjects,
} from "./temporary/subjects";

export type PageName =
  | "newSession"
  | "session"
  | "subjects"
  | "subject"
  | "note"
  | "resource"
  | "graph"
  | "settings";

export interface Page {
  name: PageName;
  id?: string | undefined;
}

export interface StudyState {
  page: Page;
  subjects: Subject[];
  notes: Note[];
  resources: Resource[];
  sessions: Session[];
  closedFolders: string[];
  agents: Agent[];
  nextId: number;
}

export type StudyAction =
  | { type: "open"; page: Page }
  | { type: "toggleFolder"; folder: string }
  | { type: "addSubject"; name: string }
  | { type: "addNote"; subjectId: string; name: string }
  | { type: "editNote"; noteId: string; text: string }
  | { type: "markKnown"; noteId: string }
  | { type: "addResources"; subjectId: string; files: File[] }
  | { type: "removeResource"; resourceId: string }
  | { type: "ask"; question: string }
  | { type: "addAgent"; agent: Agent }
  | { type: "removeAgent"; agentId: string };

export function startStudy(): StudyState {
  return {
    page: { name: "subjects" },
    subjects: temporarySubjects,
    notes: temporaryNotes,
    resources: temporaryResources,
    sessions: temporarySessions,
    closedFolders: [],
    // TEMPORARY, for display only: the student will start with no agents.
    agents: [{ id: "sample-agent", name: "Demo" }],
    nextId: 1,
  };
}

export function openSession({ page, sessions }: StudyState): Session | undefined {
  return page.name === "session" ? itemById(sessions, page.id) : undefined;
}

export function subjectIdOfChat(state: StudyState): string | undefined {
  return state.page.name === "newSession"
    ? state.page.id
    : openSession(state)?.subjectId;
}

function addSubject(state: StudyState, name: string): StudyState {
  const id = `new-${state.nextId}`;
  return {
    ...state,
    nextId: state.nextId + 1,
    subjects: [...state.subjects, { id, name }],
    page: { name: "subject", id },
  };
}

function changeNote(state: StudyState, noteId: string, change: Partial<Note>): StudyState {
  return {
    ...state,
    notes: state.notes.map((note) => (note.id === noteId ? { ...note, ...change } : note)),
  };
}

function addNote(state: StudyState, subjectId: string, name: string): StudyState {
  const id = `new-${state.nextId}`;
  return {
    ...state,
    nextId: state.nextId + 1,
    notes: [...state.notes, { id, subjectId, name, text: "", mastery: "learning" }],
    page: { name: "note", id },
  };
}

function addResources(state: StudyState, subjectId: string, files: File[]): StudyState {
  const added = files.map(
    (file, index): Resource => ({
      id: `new-${state.nextId + index}`,
      subjectId,
      name: file.name,
      addedBy: "you",
      file,
    }),
  );
  return {
    ...state,
    nextId: state.nextId + files.length,
    resources: [...state.resources, ...added],
  };
}

function removeResource(state: StudyState, resourceId: string): StudyState {
  const { subjectId } = itemById(state.resources, resourceId);
  return {
    ...state,
    resources: state.resources.filter(({ id }) => id !== resourceId),
    page: { name: "subject", id: subjectId },
  };
}

function addExchange(
  state: StudyState,
  exchange: Exchange,
  subjectId: string | undefined,
): StudyState {
  const session = openSession(state);
  if (session) {
    const exchanges = [...session.exchanges, exchange];
    return {
      ...state,
      sessions: state.sessions.map((other) =>
        other === session ? { ...session, subjectId, exchanges } : other,
      ),
    };
  }
  const id = `session-${exchange.id}`;
  const started: Session = {
    id,
    subjectId,
    name: exchange.question,
    exchanges: [exchange],
  };
  return {
    ...state,
    sessions: [started, ...state.sessions],
    page: { name: "session", id },
  };
}

function ask(state: StudyState, question: string): StudyState {
  const agent = temporaryAgent(state.agents);
  if (!agent) {
    return state;
  }
  const chatSubjectId = subjectIdOfChat(state);
  const subjectId =
    chatSubjectId ?? temporarySubjectFor(state.subjects, state.notes, question);
  const { answer, note } = temporaryReply(state.notes, subjectId, question);
  const exchange: Exchange = {
    id: `new-${state.nextId}`,
    question,
    agentName: agent.name,
    answer,
    noteId: note?.id,
    addedToSubjectId: chatSubjectId === undefined ? subjectId : undefined,
  };
  const answered = addExchange(state, exchange, subjectId);
  return {
    ...answered,
    nextId: state.nextId + 1,
    notes: !note || state.notes.includes(note) ? state.notes : [...state.notes, note],
  };
}

function addAgent(state: StudyState, agent: Agent): StudyState {
  const others = state.agents.filter(({ id }) => id !== agent.id);
  return { ...state, agents: [...others, agent] };
}

function removeAgent(state: StudyState, agentId: string): StudyState {
  return { ...state, agents: state.agents.filter(({ id }) => id !== agentId) };
}

function toggleFolder(state: StudyState, folder: string): StudyState {
  const closed = state.closedFolders;
  return {
    ...state,
    closedFolders: closed.includes(folder)
      ? closed.filter((other) => other !== folder)
      : [...closed, folder],
  };
}

export function updateStudy(state: StudyState, action: StudyAction): StudyState {
  switch (action.type) {
    case "open":
      return { ...state, page: action.page };
    case "toggleFolder":
      return toggleFolder(state, action.folder);
    case "addSubject":
      return addSubject(state, action.name);
    case "addNote":
      return addNote(state, action.subjectId, action.name);
    case "editNote":
      return changeNote(state, action.noteId, { text: action.text });
    case "markKnown":
      return changeNote(state, action.noteId, { mastery: "known" });
    case "addResources":
      return addResources(state, action.subjectId, action.files);
    case "removeResource":
      return removeResource(state, action.resourceId);
    case "ask":
      return ask(state, action.question);
    case "addAgent":
      return addAgent(state, action.agent);
    case "removeAgent":
      return removeAgent(state, action.agentId);
    default:
      return action satisfies never;
  }
}
