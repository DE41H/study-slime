import { kindOf } from "./mediaType";

function tidyLines(text: string): string {
  return text
    .replaceAll(/[^\S\n]+/gu, " ")
    .replaceAll(/ ?\n[ \n]*/gu, "\n")
    .trim();
}

async function readPdf(content: ArrayBuffer): Promise<string[]> {
  const [pdfjs, { default: workerSrc }] = await Promise.all([
    import("pdfjs-dist/legacy/build/pdf.mjs"),
    import("pdfjs-dist/legacy/build/pdf.worker.min.mjs?url"),
  ]);
  pdfjs.GlobalWorkerOptions.workerSrc = workerSrc;
  const worker = new pdfjs.PDFWorker();
  await worker.promise;
  try {
    const pdf = await pdfjs.getDocument({ data: content, worker }).promise;
    return await Promise.all(
      Array.from({ length: pdf.numPages }, async (_, index) => {
        const page = await pdf.getPage(index + 1);
        const { items } = await page.getTextContent();
        const pieces = items.map((item) =>
          "str" in item ? item.str + (item.hasEOL ? "\n" : "") : "",
        );
        return tidyLines(pieces.join(""));
      }),
    );
  } catch {
    return [];
  } finally {
    worker.destroy();
  }
}

function readHtml(text: string): string {
  const { body } = new DOMParser().parseFromString(text, "text/html");
  for (const element of body.querySelectorAll("script, style, nav, noscript, template")) {
    element.remove();
  }
  for (const element of body.querySelectorAll(
    "address, article, blockquote, br, dd, div, dt, figcaption, footer, h1, h2, h3, h4, h5, h6, header, hr, li, main, p, pre, section, table, tr",
  )) {
    element.before("\n");
    element.after("\n");
  }
  for (const cell of body.querySelectorAll("td, th")) {
    cell.after(" ");
  }
  return tidyLines(body.textContent);
}

export async function readPages(content: ArrayBuffer, mediaType: string): Promise<string[]> {
  const kind = kindOf(mediaType);
  switch (kind) {
    case "pdf":
      return readPdf(content);
    case "html":
      return [readHtml(new TextDecoder().decode(content))];
    case "text":
      return [new TextDecoder().decode(content)];
    case "image":
    case "other":
      return [];
    default:
      return kind satisfies never;
  }
}
