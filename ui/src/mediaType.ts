type FileKind = "pdf" | "image" | "html" | "text" | "other";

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
