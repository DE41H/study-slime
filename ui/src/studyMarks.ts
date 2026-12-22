interface MarkdownNode {
  type: string;
  value?: string;
  children?: MarkdownNode[];
  data?: { hName: string; hProperties: { name: string; value: string } };
}

function studyMark(name: string, value: string): MarkdownNode {
  return { type: "studyMark", data: { hName: "button", hProperties: { name, value } } };
}

function splitText(text: string): MarkdownNode[] {
  return [...text.matchAll(/\[\[(.+?)\]\]|\{\{(.+?)\}\}|(?:(?!\[\[.+?\]\]|\{\{.+?\}\}).)+/gsu)].map(
    ([value, note, term]) => {
      if (note !== undefined) {
        return studyMark("note", note.trim());
      }
      return term === undefined ? { type: "text", value } : studyMark("term", term.trim());
    },
  );
}

function markChildren(node: MarkdownNode) {
  if (node.children) {
    node.children = node.children.flatMap((child) =>
      child.type === "text" ? splitText(child.value ?? "") : child,
    );
    for (const child of node.children) {
      markChildren(child);
    }
  }
}

export function withoutStudyMarks(text: string): string {
  return text.replaceAll(
    /(```.*?(?:```|$)|`[^`\n]*`)|\[\[(.+?)\]\]|\{\{(.+?)\}\}/gsu,
    "$1$2$3",
  );
}

export function studyMarks() {
  return markChildren;
}
