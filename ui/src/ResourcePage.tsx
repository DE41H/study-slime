import { useCallback, useEffect, useState } from "react";
import { backend, messageOf } from "./backend";
import { type Resource, itemById } from "./library";
import { kindOf } from "./mediaType";
import { ResourceNotes } from "./ResourceNotes";
import { SubjectLink } from "./SubjectLink";
import { textOf } from "./textOf";
import { useStudy } from "./useStudy";

const shownType = {
  pdf: "application/pdf",
  html: "text/html;charset=utf-8",
  text: "text/plain;charset=utf-8",
};

interface FileViewProps {
  resource: Resource;
  kind: "pdf" | "image" | "html" | "text";
}

function FileView({ resource: { id, name, mediaType }, kind }: FileViewProps) {
  const [url, setUrl] = useState("");
  const [problem, setProblem] = useState("");
  useEffect(() => {
    const type = kind === "image" ? mediaType : shownType[kind];
    let shownUrl = "";
    let isLeft = false;
    const show = async () => {
      try {
        const content = await backend.resourceContent(id);
        if (!isLeft) {
          const shown =
            kind === "html" || kind === "text" ? textOf(content, mediaType) : content;
          shownUrl = URL.createObjectURL(new Blob([shown], { type }));
          setUrl(shownUrl);
        }
      } catch (error) {
        setProblem(messageOf(error));
      }
    };
    void show();
    return () => {
      isLeft = true;
      URL.revokeObjectURL(shownUrl);
    };
  }, [id, kind, mediaType]);

  if (problem !== "") {
    return <p role="alert">{problem}</p>;
  }
  if (url === "") {
    return null;
  }
  return kind === "image" ? (
    <img src={url} alt={name} />
  ) : (
    <iframe src={url} title={name} sandbox={kind === "pdf" ? undefined : ""} />
  );
}

export function ResourcePage() {
  const { state, actions } = useStudy();
  const resource = itemById(state.resources, state.page.id);
  const kind = kindOf(resource.mediaType);
  const remove = useCallback(() => {
    void actions.removeResource(resource);
  }, [actions, resource]);

  return (
    <main className="page resource">
      <SubjectLink subjectId={resource.subjectId} />
      <header>
        <h1>{resource.name}</h1>
        {resource.addedBy === "agent" && <small>Found by your agent</small>}
        {resource.reading === "unreadable" && (
          <small>
            {kind === "pdf" || kind === "image"
              ? "No text in this file. Your agents look at its pages as pictures."
              : "Your agents can’t read this file."}
          </small>
        )}
        <button type="button" onClick={remove}>
          Remove
        </button>
      </header>
      <ResourceNotes resource={resource} />
      {kind === "other" ? (
        <p className="empty">This type of file can’t be shown here.</p>
      ) : (
        <FileView resource={resource} kind={kind} />
      )}
    </main>
  );
}
