const urls = import.meta.glob<string>(
  ["../node_modules/pdfjs-dist/wasm/{jbig2,openjpeg}.wasm", "../node_modules/pdfjs-dist/cmaps/*.bcmap"],
  { query: "?url", import: "default", eager: true },
);

const urlsByName = new Map(
  Object.entries(urls).map(([path, url]) => [path.replace(/^.*\//u, ""), url]),
);

export class PdfFiles {
  async fetch({ filename }: { filename: string }): Promise<Uint8Array> {
    const url = urlsByName.get(filename);
    if (url === undefined) {
      throw new Error(`StudySlime has no ${filename}.`);
    }
    const response = await fetch(url);
    if (!response.ok) {
      throw new Error(`${filename} couldn’t be loaded.`);
    }
    return new Uint8Array(await response.arrayBuffer());
  }
}
