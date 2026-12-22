import type { ComponentProps } from "react";
import ReactMarkdown, { type Components } from "react-markdown";
import remarkGfm from "remark-gfm";
import { noteNamed } from "./library";
import { PageLink } from "./PageLink";
import { openSubjectId } from "./study";
import { studyMarks } from "./studyMarks";
import { Term } from "./Term";
import { useStudy } from "./useStudy";

function NoteLink({ name }: { name: string }) {
  const { state } = useStudy();
  const note = noteNamed(state.notes, name, openSubjectId(state));

  return note ? (
    <PageLink to="note" id={note.id} className="link">
      {name}
    </PageLink>
  ) : (
    name
  );
}

function StudyMark({ name, value }: ComponentProps<"button">) {
  return name === "note" ? (
    <NoteLink name={String(value)} />
  ) : (
    <Term name={String(value)} />
  );
}

function WebLink({ href = "", children }: ComponentProps<"a">) {
  const isAddressShown =
    href === "" || href.startsWith("#") || (typeof children === "string" && href.endsWith(children));

  return (
    <>
      {children}
      {!isAddressShown && <small> ({href})</small>}
    </>
  );
}

function ImageText({ alt }: ComponentProps<"img">) {
  return alt;
}

function LineBreak() {
  return null;
}

const plugins = [remarkGfm, studyMarks];

const components: Components = {
  h1: "h2",
  h2: "h3",
  h4: "h3",
  h5: "h3",
  h6: "h3",
  a: WebLink,
  img: ImageText,
  br: LineBreak,
  button: StudyMark,
};

export function Markdown({ text }: { text: string }) {
  return (
    <div className="markdown">
      <ReactMarkdown remarkPlugins={plugins} components={components}>
        {text}
      </ReactMarkdown>
    </div>
  );
}
