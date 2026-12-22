import { backend, messageOf } from "./backend";
import type { Picture, Resource, WantedPicture } from "./library";
import { kindOf } from "./mediaType";
import { openPdf } from "./openPdf";

const fullPage = { width: 1400, height: 1400 };
const smallPage = { width: 380, height: 520 };
const sheetColumns = 4;
const quality = 0.8;
const pause = 300;

type Size = typeof fullPage;

interface OpenResource {
  id: number;
  draw: (page: number, limit: Size) => HTMLCanvasElement | Promise<HTMLCanvasElement>;
  close: () => void;
}

function blankCanvas({ width, height }: Size) {
  const canvas = document.createElement("canvas");
  canvas.width = Math.round(width);
  canvas.height = Math.round(height);
  const context = canvas.getContext("2d");
  if (!context) {
    throw new Error("This computer couldn’t draw the page.");
  }
  context.fillStyle = "white";
  context.fillRect(0, 0, canvas.width, canvas.height);
  return { canvas, context };
}

function scaleWithin({ width, height }: Size, limit: Size): number {
  return Math.min(limit.width / width, limit.height / height);
}

async function openPdfPages(content: ArrayBuffer): Promise<Omit<OpenResource, "id">> {
  const { pdf, close } = await openPdf(content);
  return {
    close,
    draw: async (number, limit) => {
      const page = await pdf.getPage(number);
      const scale = scaleWithin(page.getViewport({ scale: 1 }), limit);
      const viewport = page.getViewport({ scale });
      const { canvas } = blankCanvas(viewport);
      await page.render({ canvas, viewport, intent: "print" }).promise;
      page.cleanup();
      return canvas;
    },
  };
}

async function openImage(
  content: ArrayBuffer,
  mediaType: string,
): Promise<Omit<OpenResource, "id">> {
  const url = URL.createObjectURL(new Blob([content], { type: mediaType }));
  const image = new Image();
  image.src = url;
  try {
    await image.decode();
  } catch {
    URL.revokeObjectURL(url);
    throw new Error("This picture can’t be opened.");
  }
  return {
    close: () => {
      URL.revokeObjectURL(url);
    },
    draw: (_, limit) => {
      const size = { width: image.naturalWidth, height: image.naturalHeight };
      const scale = Math.min(scaleWithin(size, limit), 1);
      const { canvas, context } = blankCanvas({
        width: size.width * scale,
        height: size.height * scale,
      });
      context.drawImage(image, 0, 0, canvas.width, canvas.height);
      return canvas;
    },
  };
}

async function openPages(
  content: ArrayBuffer,
  mediaType: string,
): Promise<Omit<OpenResource, "id">> {
  const kind = kindOf(mediaType);
  if (kind === "pdf") {
    return openPdfPages(content);
  }
  if (kind === "image") {
    return openImage(content, mediaType);
  }
  throw new Error("Only PDFs and image files have pages to look at. Use read_resource.");
}

async function drawSheet(
  resource: OpenResource,
  { firstPage, lastPage }: WantedPicture,
): Promise<HTMLCanvasElement> {
  const count = lastPage - firstPage + 1;
  const { canvas, context } = blankCanvas({
    width: smallPage.width * Math.min(count, sheetColumns),
    height: smallPage.height * Math.ceil(count / sheetColumns),
  });
  const pages = await Promise.all(
    Array.from({ length: count }, async (_, index) =>
      resource.draw(firstPage + index, smallPage),
    ),
  );
  context.font = "bold 22px sans-serif";
  context.textBaseline = "top";
  for (const [index, page] of pages.entries()) {
    const x = (index % sheetColumns) * smallPage.width;
    const y = Math.floor(index / sheetColumns) * smallPage.height;
    const label = String(firstPage + index);
    context.drawImage(page, x, y);
    context.strokeRect(x, y, smallPage.width, smallPage.height);
    context.fillStyle = "black";
    context.fillRect(x, y, context.measureText(label).width + 12, 28);
    context.fillStyle = "white";
    context.fillText(label, x + 6, y + 4);
  }
  return canvas;
}

export class PageArtist {
  readonly #findResource: (id: number) => Resource | undefined;
  #open: OpenResource | undefined;
  #answersRunning = 0;
  #isDrawing = false;

  constructor(findResource: (id: number) => Resource | undefined) {
    this.#findResource = findResource;
  }

  start() {
    this.#answersRunning += 1;
    if (!this.#isDrawing) {
      this.#isDrawing = true;
      void this.#drawWanted();
    }
  }

  stop() {
    this.#answersRunning -= 1;
  }

  async #drawWanted() {
    if (this.#answersRunning === 0) {
      this.#close();
      this.#isDrawing = false;
      return;
    }
    let isIdle = true;
    try {
      const wanted = await backend.wantedPicture();
      if (wanted) {
        await backend.savePicture(wanted, await this.#picture(wanted));
        isIdle = false;
      }
    } catch (error) {
      console.error("Pages couldn’t be drawn.", error);
    }
    if (isIdle) {
      await new Promise((resolve) => {
        setTimeout(resolve, pause);
      });
    }
    await this.#drawWanted();
  }

  async #picture(wanted: WantedPicture): Promise<Picture> {
    try {
      const resource = this.#findResource(wanted.resourceId);
      return resource
        ? { image: await this.#draw(wanted, resource) }
        : { problem: "That resource was removed." };
    } catch (error) {
      return { problem: `Those pages couldn’t be drawn. ${messageOf(error)}` };
    }
  }

  async #draw(wanted: WantedPicture, resource: Resource): Promise<string> {
    const open = await this.#openResource(resource);
    const canvas =
      wanted.firstPage === wanted.lastPage
        ? await open.draw(wanted.firstPage, fullPage)
        : await drawSheet(open, wanted);
    return canvas.toDataURL("image/jpeg", quality).replace(/^.*,/u, "");
  }

  #close() {
    this.#open?.close();
    this.#open = undefined;
  }

  async #openResource({ id, mediaType }: Resource): Promise<OpenResource> {
    if (this.#open?.id !== id) {
      this.#close();
      const pages = await openPages(await backend.resourceContent(id), mediaType);
      this.#open = { id, ...pages };
    }
    return this.#open;
  }
}
