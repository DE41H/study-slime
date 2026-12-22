import { backend, messageOf } from "./backend";
import type { Preparation } from "./library";
import type { PageArtist } from "./PageArtist";

const longestWait = 3600;

interface Study {
  reload: () => Promise<void>;
  report: (problem: string) => void;
}

export class NoteMaker {
  readonly #artist: PageArtist;
  readonly #study: Study;
  #isMaking = false;
  #waiting: number | undefined;

  constructor(artist: PageArtist, study: Study) {
    this.#artist = artist;
    this.#study = study;
  }

  stopWaiting() {
    window.clearTimeout(this.#waiting);
    this.#waiting = undefined;
  }

  #wait(seconds: number) {
    this.#waiting = window.setTimeout(
      () => {
        this.stopWaiting();
        void this.#study.reload();
      },
      Math.min(seconds, longestWait) * 1000,
    );
  }

  async makeWanted(preparations: Preparation[]) {
    const isBusy = this.#isMaking || this.#waiting !== undefined;
    if (isBusy || !preparations.some(({ state }) => state === "wanted")) {
      return;
    }
    this.#isMaking = true;
    this.#artist.start();
    let problem = "";
    try {
      const seconds = await backend.prepareNext();
      if (seconds !== null) {
        this.#wait(seconds);
      }
    } catch (error) {
      problem = messageOf(error);
    }
    this.#artist.stop();
    this.#isMaking = false;
    if (problem === "") {
      await this.#study.reload();
    } else {
      this.#study.report(`Notes couldn’t be made from your resources. ${problem}`);
    }
  }
}
