import type { ActionDispatch } from "react";
import { backend, messageOf } from "./backend";
import type { ChosenSubject, Library, Note, Resource } from "./library";
import { NoteMaker } from "./NoteMaker";
import { PageArtist } from "./PageArtist";
import { readPages } from "./readPages";
import type { FolderImport, Page, StudyAction } from "./study";

const savingDelay = 1000;

interface UnsavedNote {
  base: string;
  text: string;
}

export class StudyActions {
  readonly #dispatch: ActionDispatch<[StudyAction]>;
  readonly #unsavedNotes = new Map<number, UnsavedNote>();
  readonly #triedResourceIds = new Set<number>();
  readonly #artist = new PageArtist((id) =>
    this.#resources.find((resource) => resource.id === id),
  );
  readonly #noteMaker = new NoteMaker(this.#artist, this);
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

  editNote({ id: noteId, text: shownText }: Note, text: string) {
    this.#dispatch({ type: "editNote", noteId, text });
    const base = this.#unsavedNotes.get(noteId)?.base ?? shownText;
    this.#unsavedNotes.set(noteId, { base, text });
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
          await backend.addResource(subjectId, file.name, file.type, content);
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
      this.#triedResourceIds.delete(id);
      this.#open({ name: "subject", id: subjectId });
    });
  }

  async makeNotes(resourceId: number) {
    this.#noteMaker.stopWaiting();
    await this.#change(async () => backend.makeNotes(resourceId));
  }

  async pauseNotes(resourceId: number) {
    await this.#change(async () => backend.pauseNotes(resourceId));
  }

  async addSuggestion(suggestionId: number) {
    await this.#change(async () => backend.addSuggestion(suggestionId));
  }

  async scanFolder() {
    try {
      const folder = await backend.chooseFolder();
      if (folder !== null) {
        this.#showImport({ step: "scanning" });
        this.#showImport({
          step: "review",
          scan: await backend.scanFolder(folder),
          unticked: [],
        });
      }
    } catch (error) {
      this.#showImport({ step: "start" });
      this.report(messageOf(error));
    }
  }

  async importFiles(subjects: ChosenSubject[]) {
    this.#showImport({ step: "adding" });
    const isImported = await this.#change(async () => {
      const { problems } = await backend.importFiles(subjects);
      if (problems.length > 0) {
        this.report(problems.join(" "));
      }
    });
    this.#showImport({ step: "start" });
    if (isImported) {
      this.#open({ name: "subjects" });
    }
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
    this.#noteMaker.stopWaiting();
    await this.reload();
  }

  async removeAgent(providerId: string) {
    await this.#change(async () => backend.removeAgent(providerId));
  }

  #showImport(folderImport: FolderImport) {
    this.#dispatch({ type: "import", folderImport });
  }

  #open(page: Page) {
    this.#dispatch({ type: "open", page });
  }

  #show(library: Library) {
    const notes = library.notes.map((note) => ({
      ...note,
      text: this.#unsavedNotes.get(note.id)?.text ?? note.text,
    }));
    this.#dispatch({ type: "load", library: { ...library, notes } });
    this.#resources = library.resources;
    void this.#noteMaker.makeWanted(library.preparations);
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
    this.#artist.start();
    await this.#change(async () => backend.answer(exchangeId));
    this.#artist.stop();
  }

  async #saveWaitingNotes() {
    const waiting = [...this.#unsavedNotes];
    if (waiting.length === 0) {
      return;
    }
    await Promise.all(
      waiting.map(async ([noteId, note]) => this.#saveNote(noteId, note)),
    );
    await this.reload();
  }

  async #saveNote(noteId: number, { base, text }: UnsavedNote) {
    try {
      await backend.editNote(noteId, base, text);
    } catch (error) {
      this.report(`Your note isn’t saved yet. ${messageOf(error)}`);
      return;
    }
    const newest = this.#unsavedNotes.get(noteId)?.text ?? text;
    if (newest === text) {
      this.#unsavedNotes.delete(noteId);
    } else {
      this.#unsavedNotes.set(noteId, { base: text, text: newest });
    }
  }

  async #readWaitingResources() {
    const resource = this.#resources.find(
      ({ id, reading, pages }) =>
        (reading === "waiting" || pages === null) && !this.#triedResourceIds.has(id),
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
