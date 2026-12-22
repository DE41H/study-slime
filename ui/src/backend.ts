import type { ChosenSubject, FolderScan, Library, Picture, WantedPicture } from "./library";

export type WindowAction = "close" | "minimize" | "toggleMaximize";

interface AppWindow extends Record<WindowAction, () => Promise<void>> {
  onCloseRequested: (
    act: (event: { preventDefault: () => void }) => Promise<void>,
  ) => Promise<() => Promise<void>>;
}

declare global {
  interface Window {
    __TAURI__?: {
      core: {
        invoke: <Result>(
          command: string,
          input?: Record<string, unknown> | ArrayBuffer,
          options?: { headers: Record<string, string> },
        ) => Promise<Result>;
      };
      window: { getCurrentWindow: () => AppWindow };
    };
  }
}

const { __TAURI__: tauri } = window;

export const appWindow = tauri?.window.getCurrentWindow();

async function run<Result>(
  command: string,
  input?: Record<string, unknown> | ArrayBuffer,
  headers: Record<string, string> = {},
): Promise<Result> {
  if (!tauri) {
    throw new Error("Open StudySlime as a desktop app to use it.");
  }
  return tauri.core.invoke<Result>(command, input, { headers });
}

export function messageOf(error: unknown): string {
  return error instanceof Error ? error.message : String(error);
}

export const backend = {
  load: async () => run<Library>("load"),
  addSubject: async (name: string) => run<number>("add_subject", { name }),
  addNote: async (subjectId: number, name: string) =>
    run<number>("add_note", { subjectId, name }),
  editNote: async (noteId: number, base: string, text: string) =>
    run<null>("edit_note", { noteId, base, text }),
  markKnown: async (noteId: number) => run<null>("mark_known", { noteId }),
  addResource: async (
    subjectId: number,
    name: string,
    mediaType: string,
    content: ArrayBuffer,
  ) =>
    run<number>("add_resource", content, {
      "subject-id": String(subjectId),
      "media-type": mediaType,
      name: encodeURIComponent(name),
    }),
  resourceContent: async (resourceId: number) =>
    run<ArrayBuffer>("resource_content", { resourceId }),
  indexResource: async (resourceId: number, pages: string[]) =>
    run<null>("index_resource", { resourceId, pages }),
  removeResource: async (resourceId: number) =>
    run<null>("remove_resource", { resourceId }),
  wantedPicture: async () => run<WantedPicture | null>("wanted_picture"),
  savePicture: async (wanted: WantedPicture, picture: Picture) =>
    run<null>("save_picture", { wanted, picture }),
  makeNotes: async (resourceId: number) => run<null>("make_notes", { resourceId }),
  pauseNotes: async (resourceId: number) => run<null>("pause_notes", { resourceId }),
  prepareNext: async () => run<number | null>("prepare_next"),
  addSuggestion: async (suggestionId: number) =>
    run<null>("add_suggestion", { suggestionId }),
  chooseFolder: async () => run<string | null>("choose_folder"),
  scanFolder: async (folder: string) => run<FolderScan>("scan_folder", { folder }),
  importFiles: async (subjects: ChosenSubject[]) =>
    run<{ added: number; problems: string[] }>("import_files", { subjects }),
  ask: async (sessionId: number | null, subjectId: number | null, question: string) =>
    run<{ sessionId: number; exchangeId: number }>("ask", {
      sessionId,
      subjectId,
      question,
    }),
  answer: async (exchangeId: number) => run<null>("answer", { exchangeId }),
  retry: async (exchangeId: number) => run<null>("retry", { exchangeId }),
  moveSession: async (sessionId: number, subjectId: number | null) =>
    run<null>("move_session", { sessionId, subjectId }),
  addAgent: async (providerId: string, apiKey: string | null) =>
    run<null>("add_agent", { providerId, apiKey }),
  removeAgent: async (providerId: string) => run<null>("remove_agent", { providerId }),
};
