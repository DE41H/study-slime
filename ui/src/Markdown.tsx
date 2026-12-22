import { noteNamed } from "./library";
import { PageLink } from "./PageLink";
import { useStudy } from "./useStudy";

function NoteLink({ name }: { name: string }) {
  const note = noteNamed(useStudy().state.notes, name);

  return note ? (
    <PageLink to="note" id={note.id} className="link">
      {name}
    </PageLink>
  ) : (
    name
  );
}

function Inline({ text }: { text: string }) {
  return [...text.matchAll(/\*\*.+?\*\*|`.+?`|\[\[.+?\]\]|[^*`[]+|./gu)].map(
    ({ 0: token, index }) => {
      if (/^\*\*.+\*\*$/u.test(token)) {
        return <strong key={index}>{token.slice(2, -2)}</strong>;
      }
      if (/^`.+`$/u.test(token)) {
        return <code key={index}>{token.slice(1, -1)}</code>;
      }
      return token.startsWith("[[") ? (
        <NoteLink key={index} name={token.slice(2, -2)} />
      ) : (
        token
      );
    },
  );
}

function Block({ text }: { text: string }) {
  if (text.startsWith("```")) {
    return (
      <pre>
        <code>{text.replaceAll(/^```.*\n|\n```$/gu, "")}</code>
      </pre>
    );
  }
  if (text.startsWith("- ")) {
    return (
      <ul>
        {[...text.matchAll(/^.+$/gmu)].map(({ 0: item, index }) => (
          <li key={index}>
            <Inline text={item.replace(/^- /u, "")} />
          </li>
        ))}
      </ul>
    );
  }
  if (text.startsWith("# ")) {
    return <h2>{text.slice(2)}</h2>;
  }
  return text.startsWith("## ") ? (
    <h3>{text.slice(3)}</h3>
  ) : (
    <p>
      <Inline text={text} />
    </p>
  );
}

// TEMPORARY, for display only: covers just the Markdown used by the sample notes.
// Replace it with a Markdown library once agents write the notes.
export function Markdown({ text }: { text: string }) {
  return (
    <div className="markdown">
      {[...text.matchAll(/```[\s\S]*?```|(?:(?!\n\n|```)[\s\S])+/gu)]
        .map(({ 0: block, index }) => ({ block: block.trim(), index }))
        .filter(({ block }) => block !== "")
        .map(({ block, index }) => (
          <Block key={index} text={block} />
        ))}
    </div>
  );
}
