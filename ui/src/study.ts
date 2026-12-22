import { type FolderScan, type Library, type Session, itemById } from "./library";

export type PageName =
  | "newSession"
  | "session"
  | "subjects"
  | "subject"
  | "note"
  | "resource"
  | "graph"
  | "import"
  | "settings";

export interface Page {
  name: PageName;
  id?: number | undefined;
}

export type FolderImport =
  | { step: "start" | "scanning" | "adding" }
  | { step: "review"; scan: FolderScan; unticked: string[] };

export interface StudyState extends Library {
  page: Page;
  folderImport: FolderImport;
  closedFolders: string[];
  isLoaded: boolean;
  problem: string | undefined;
}

export type StudyAction =
  | { type: "open"; page: Page }
  | { type: "toggleFolder"; folder: string }
  | { type: "load"; library: Library }
  | { type: "editNote"; noteId: number; text: string }
  | { type: "import"; folderImport: FolderImport }
  | { type: "report"; problem: string | undefined };

export const startingStudy: StudyState = {
  page: { name: "subjects" },
  folderImport: { step: "start" },
  subjects: [],
  notes: [],
  resources: [],
  noteResources: [],
  preparations: [],
  sessions: [],
  suggestions: [],
  agents: [],
  providers: [],
  closedFolders: [],
  isLoaded: false,
  problem: undefined,
};

export function openSession({ page, sessions }: StudyState): Session | undefined {
  return page.name === "session" ? itemById(sessions, page.id) : undefined;
}

export function openSubjectId(state: StudyState): number | null {
  const { page, notes } = state;
  if (page.name === "newSession") {
    return page.id ?? null;
  }
  return page.name === "note"
    ? itemById(notes, page.id).subjectId
    : (openSession(state)?.subjectId ?? null);
}

export function isPageMissing(state: StudyState): boolean {
  const { page, subjects, notes, resources, sessions } = state;
  const items = new Map<PageName, { id: number }[]>([
    ["subject", subjects],
    ["note", notes],
    ["resource", resources],
    ["session", sessions],
  ]).get(page.name);
  return items !== undefined && !items.some(({ id }) => id === page.id);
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
    case "load":
      return {
        ...state,
        ...action.library,
        isLoaded: true,
        problem: state.isLoaded ? state.problem : undefined,
      };
    case "editNote":
      return {
        ...state,
        notes: state.notes.map((note) =>
          note.id === action.noteId ? { ...note, text: action.text } : note,
        ),
      };
    case "import":
      return { ...state, folderImport: action.folderImport };
    case "report":
      return { ...state, problem: action.problem };
    default:
      return action satisfies never;
  }
}
