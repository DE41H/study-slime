import type { Library } from "./library";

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
  editNote: async (noteId: number, text: string) =>
    run<null>("edit_note", { noteId, text }),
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
