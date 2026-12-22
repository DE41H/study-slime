function encodingOf(content: ArrayBuffer, mediaType: string): string {
  const [first, second] = new Uint8Array(content.slice(0, 2));
  if (first === 0xff && second === 0xfe) {
    return "utf-16le";
  }
  if (first === 0xfe && second === 0xff) {
    return "utf-16be";
  }
  const beginning = new TextDecoder("latin1").decode(content.slice(0, 1024));
  if (beginning.startsWith("ï»¿")) {
    return "utf-8";
  }
  const declared =
    /charset="?([^\s;"]+)/iu.exec(mediaType) ??
    (mediaType.startsWith("text/html")
      ? /<meta[^>]+charset=["']?([^\s;"'/>]+)/iu.exec(beginning)
      : null);
  return declared?.[1] ?? "utf-8";
}

export function textOf(content: ArrayBuffer, mediaType: string): string {
  return new TextDecoder(encodingOf(content, mediaType)).decode(content);
}
