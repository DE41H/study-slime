import type { ActionDispatch } from "react";
import { backend, messageOf } from "./backend";
import type { Library, Resource } from "./library";
import { mediaTypeOf } from "./mediaType";
import { readPages } from "./readPages";
import type { Page, StudyAction } from "./study";

const savingDelay = 1000;

export class StudyActions {
  readonly #dispatch: ActionDispatch<[StudyAction]>;
  readonly #unsavedNotes = new Map<number, string>();
  readonly #triedResourceIds = new Set<number>();
  #resources: Resource[] = [];
  #isReading = false;
  #loadsStarted = 0;
  #newestLoad = 0;
  #savingTimer: number | undefined;
  #saving = Promise.resolve();

  constructor(dispatch: ActionDispatch<[StudyAction]>) {
    this.#dispatch = dispatch;
  }

  report(problem: string) {
    this.#dispatch({ type: "report", problem });
  }

  async reload() {
    this.#loadsStarted += 1;
    const turn = this.#loadsStarted;
    try {
      const library = await backend.load();
      if (turn > this.#newestLoad) {
        this.#newestLoad = turn;
        this.#show(library);
      }
    } catch (error) {
      this.report(messageOf(error));
    }
  }

  async addSubject(name: string) {
    const id = await backend.addSubject(name);
    await this.reload();
    this.#open({ name: "subject", id });
  }

  async addNote(subjectId: number, name: string) {
    const id = await backend.addNote(subjectId, name);
    await this.reload();
    this.#open({ name: "note", id });
  }

  editNote(noteId: number, text: string) {
    this.#dispatch({ type: "editNote", noteId, text });
    this.#unsavedNotes.set(noteId, text);
    this.#savingTimer ??= window.setTimeout(() => {
      void this.saveNotes();
    }, savingDelay);
  }

  async saveNotes(): Promise<boolean> {
    window.clearTimeout(this.#savingTimer);
    this.#savingTimer = undefined;
    this.#saving = this.#saving.then(async () => this.#saveWaitingNotes());
    await this.#saving;
    return this.#unsavedNotes.size === 0;
  }

  async markKnown(noteId: number) {
    await this.#change(async () => backend.markKnown(noteId));
  }

  async addResources(subjectId: number, files: File[]) {
    const problems = await Promise.all(
      files.map(async (file) => {
        try {
          const content = await file.arrayBuffer();
          await backend.addResource(subjectId, file.name, mediaTypeOf(file), content);
          return [];
        } catch (error) {
          return [`${file.name}: ${messageOf(error)}`];
        }
      }),
    );
    if (problems.flat().length > 0) {
      this.report(problems.flat().join(" "));
    }
    await this.reload();
  }

  async removeResource({ id, subjectId }: Resource) {
    await this.#change(async () => {
      await backend.removeResource(id);
      this.#open({ name: "subject", id: subjectId });
    });
  }

  async ask(
    sessionId: number | null,
    subjectId: number | null,
    question: string,
  ): Promise<boolean> {
    try {
      const asked = await backend.ask(sessionId, subjectId, question);
      await this.reload();
      if (sessionId === null) {
        this.#open({ name: "session", id: asked.sessionId });
      }
      void this.#answer(asked.exchangeId);
      return true;
    } catch (error) {
      this.report(messageOf(error));
      return false;
    }
  }

  async retry(exchangeId: number) {
    if (await this.#change(async () => backend.retry(exchangeId))) {
      await this.#answer(exchangeId);
    }
  }

  async moveSession(sessionId: number, subjectId: number | null) {
    await this.#change(async () => backend.moveSession(sessionId, subjectId));
  }

  async addAgent(providerId: string, apiKey: string | null) {
    await backend.addAgent(providerId, apiKey);
    await this.reload();
  }

  async removeAgent(providerId: string) {
    await this.#change(async () => backend.removeAgent(providerId));
  }

  #open(page: Page) {
    this.#dispatch({ type: "open", page });
  }

  #show(library: Library) {
    const notes = library.notes.map((note) => ({
      ...note,
      text: this.#unsavedNotes.get(note.id) ?? note.text,
    }));
    this.#dispatch({ type: "load", library: { ...library, notes } });
    this.#resources = library.resources;
    if (!this.#isReading) {
      void this.#readWaitingResources();
    }
  }

  async #change(act: () => Promise<unknown>): Promise<boolean> {
    let isChanged = true;
    try {
      await act();
    } catch (error) {
      isChanged = false;
      this.report(messageOf(error));
    }
    await this.reload();
    return isChanged;
  }

  async #answer(exchangeId: number) {
    await this.#change(async () => backend.answer(exchangeId));
  }

  async #saveWaitingNotes() {
    const waiting = [...this.#unsavedNotes];
    if (waiting.length === 0) {
      return;
    }
    try {
      await Promise.all(
        waiting.map(async ([noteId, text]) => backend.editNote(noteId, text)),
      );
    } catch (error) {
      this.report(`Your note isn’t saved yet. ${messageOf(error)}`);
      return;
    }
    await this.reload();
    for (const [noteId, text] of waiting) {
      if (this.#unsavedNotes.get(noteId) === text) {
        this.#unsavedNotes.delete(noteId);
      }
    }
  }

  async #readWaitingResources() {
    const resource = this.#resources.find(
      ({ id, reading }) => reading === "waiting" && !this.#triedResourceIds.has(id),
    );
    this.#isReading = resource !== undefined;
    if (!resource) {
      return;
    }
    const { id, name, mediaType } = resource;
    this.#triedResourceIds.add(id);
    let problem = "";
    try {
      const content = await backend.resourceContent(id);
      await backend.indexResource(id, await readPages(content, mediaType));
    } catch (error) {
      problem = `${name} could not be read for your agents. ${messageOf(error)}`;
    }
    await this.reload();
    if (problem !== "" && this.#resources.some((other) => other.id === id)) {
      this.report(problem);
    }
    await this.#readWaitingResources();
  }
}
