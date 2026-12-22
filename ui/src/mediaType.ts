type FileKind = "pdf" | "image" | "html" | "text" | "other";

const typeByExtension: Record<string, string> = {
  pdf: "application/pdf",
  html: "text/html",
  htm: "text/html",
  md: "text/markdown",
  markdown: "text/markdown",
  csv: "text/csv",
};

const plainTextExtensions = new Set(
  "txt text tex rst log json yaml yml toml xml ini py ipynb js mjs jsx ts mts tsx css c h cc cpp hpp cs java kt go rs rb php swift r jl m sql sh bat lua pl hs scala dart asm s v vhd".split(
    " ",
  ),
);

export function mediaTypeOf({ name, type }: File): string {
  const extension = name.split(".").at(-1)?.toLowerCase() ?? "";
  return (
    typeByExtension[extension] ??
    (plainTextExtensions.has(extension)
      ? "text/plain"
      : type || "application/octet-stream")
  );
}

export function kindOf(mediaType: string): FileKind {
  if (mediaType.startsWith("application/pdf")) {
    return "pdf";
  }
  if (mediaType.startsWith("image/")) {
    return "image";
  }
  if (/^(?:text\/html|application\/xhtml)/u.test(mediaType)) {
    return "html";
  }
  return /^(?:text\/|application\/(?:json|xml|javascript))/u.test(mediaType)
    ? "text"
    : "other";
}
