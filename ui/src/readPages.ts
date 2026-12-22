import { kindOf } from "./mediaType";
import { openPdf } from "./openPdf";
import { textOf } from "./textOf";

function tidyLines(text: string): string {
  return text
    .replaceAll(/[^\S\n]+/gu, " ")
    .replaceAll(/ ?\n[ \n]*/gu, "\n")
    .trim();
}

function splitText(text: string): string[] {
  const pages = text
    .replaceAll(/[A-Za-z0-9+/=]{1000,}/gu, "[embedded data]")
    .match(/.{1500,3000}(?=\n)|.{1,3000}(?=\s|$)|.{1,3000}/gsu);
  return (pages ?? []).map((page) => page.trim()).filter((page) => page !== "");
}

async function readPdf(content: ArrayBuffer): Promise<string[]> {
  const { pdf, close } = await openPdf(content);
  try {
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
  } finally {
    close();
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
      return splitText(readHtml(textOf(content, mediaType)));
    case "text":
      return splitText(textOf(content, mediaType));
    case "image":
      return [""];
    case "other":
      return [];
    default:
      return kind satisfies never;
  }
}
