import { useCallback } from "react";
import { itemById } from "./library";
import { SubjectLink } from "./SubjectLink";
import { useStudy } from "./useStudy";

function FileView({ file }: { file: File }) {
  const isPdf = file.type === "application/pdf";
  const isText = file.type.startsWith("text/") || file.name.endsWith(".md");
  const show = useCallback(
    (element: HTMLIFrameElement | HTMLImageElement | null) => {
      const url = URL.createObjectURL(
        isText ? new Blob([file], { type: "text/plain;charset=utf-8" }) : file,
      );
      element?.setAttribute("src", url);
      return () => {
        URL.revokeObjectURL(url);
      };
    },
    [file, isText],
  );

  if (file.type.startsWith("image/")) {
    return <img ref={show} alt={file.name} />;
  }
  return isPdf || isText ? (
    <iframe ref={show} title={file.name} sandbox={isPdf ? undefined : ""} />
  ) : (
    <p className="empty">This type of file can’t be shown here.</p>
  );
}

export function ResourcePage() {
  const { state, dispatch } = useStudy();
  const resource = itemById(state.resources, state.page.id);
  const remove = useCallback(() => {
    dispatch({ type: "removeResource", resourceId: resource.id });
  }, [dispatch, resource.id]);

  return (
    <main className="page resource">
      <SubjectLink subjectId={resource.subjectId} />
      <header>
        <h1>{resource.name}</h1>
        {resource.addedBy === "agent" && <small>Found by your agent</small>}
        <button type="button" onClick={remove}>
          Remove
        </button>
      </header>
      {resource.file ? (
        <FileView file={resource.file} />
      ) : (
        // TEMPORARY, for display only: sample resources have no file behind them.
        <p className="empty">This sample has no file.</p>
      )}
    </main>
  );
}
