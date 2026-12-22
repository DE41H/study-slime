import { backend, messageOf } from "./backend";
import type { Preparation } from "./library";
import type { PageArtist } from "./PageArtist";

interface Study {
  reload: () => Promise<void>;
  report: (problem: string) => void;
}

export class NoteMaker {
  readonly #artist: PageArtist;
  readonly #study: Study;
  #isMaking = false;

  constructor(artist: PageArtist, study: Study) {
    this.#artist = artist;
    this.#study = study;
  }

  async makeWanted(preparations: Preparation[]) {
    if (this.#isMaking || !preparations.some(({ state }) => state === "wanted")) {
      return;
    }
    this.#isMaking = true;
    this.#artist.start();
    let problem = "";
    try {
      await backend.prepareNext();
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
