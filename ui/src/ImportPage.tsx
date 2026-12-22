import { type ChangeEvent, type SubmitEvent, useCallback } from "react";
import type { FolderScan } from "./library";
import { useStudy } from "./useStudy";

function filesLeftOut(unreadable: number): string {
  return unreadable === 0 ? "" : ` Files or folders that couldn’t be opened: ${unreadable}.`;
}

function useStartOver() {
  const { dispatch } = useStudy();
  return useCallback(() => {
    dispatch({ type: "import", folderImport: { step: "start" } });
  }, [dispatch]);
}

function NothingFound({ scan: { filesSeen, unreadable } }: { scan: FolderScan }) {
  const startOver = useStartOver();

  return (
    <>
      <p>
        {filesSeen === 0
          ? "No new documents were found in that folder."
          : `None of the ${filesSeen} new documents there look like study material.`}
        {filesLeftOut(unreadable)}
      </p>
      <div>
        <button type="button" className="primary" onClick={startOver}>
          Choose another folder
        </button>
      </div>
    </>
  );
}

interface ReviewProps {
  scan: FolderScan;
  unticked: string[];
}

function FoundFiles({ scan, unticked }: ReviewProps) {
  const { dispatch } = useStudy();
  const tick = useCallback(
    ({ target: { checked, value } }: ChangeEvent<HTMLInputElement>) => {
      const others = unticked.filter((path) => path !== value);
      dispatch({
        type: "import",
        folderImport: {
          step: "review",
          scan,
          unticked: checked ? others : [...others, value],
        },
      });
    },
    [dispatch, scan, unticked],
  );

  return scan.subjects.map(({ name, files }) => (
    <fieldset key={name}>
      <legend>{name}</legend>
      {files.map(({ path, shownPath }) => (
        <label key={path}>
          <input
            type="checkbox"
            name={name}
            value={path}
            checked={!unticked.includes(path)}
            onChange={tick}
          />
          {shownPath}
        </label>
      ))}
    </fieldset>
  ));
}

function ReviewForm({ scan, unticked }: ReviewProps) {
  const { subjects, unreadable } = scan;
  const { actions } = useStudy();
  const startOver = useStartOver();
  const add = useCallback(
    (event: SubmitEvent<HTMLFormElement>) => {
      event.preventDefault();
      const fields = new FormData(event.currentTarget);
      const chosen = subjects
        .map(({ name }) => ({ name, paths: fields.getAll(name).map(String) }))
        .filter(({ paths }) => paths.length > 0);
      void actions.importFiles(chosen);
    },
    [actions, subjects],
  );

  return (
    <form className="import" onSubmit={add}>
      <p>
        Untick anything you don’t want in your library.
        {filesLeftOut(unreadable)}
      </p>
      <p className="empty">
        Your agents make notes from every file you add, which counts towards your AI plan.
        You can pause this on a file’s page.
      </p>
      <FoundFiles scan={scan} unticked={unticked} />
      <div className="actions">
        <button type="button" onClick={startOver}>
          Cancel
        </button>
        <button type="submit" className="primary">
          Add ticked files
        </button>
      </div>
    </form>
  );
}

function ImportStep() {
  const { state, actions } = useStudy();
  const { folderImport, agents } = state;
  const scan = useCallback(() => {
    void actions.scanFolder();
  }, [actions]);

  switch (folderImport.step) {
    case "start":
      return (
        <>
          <p>
            Choose a folder and StudySlime finds the study material in it, sorts it into
            subjects and shows you the list before adding anything.
          </p>
          <p className="empty">
            Only file names and folder names are sent to your AI provider to sort them.
          </p>
          {agents.length === 0 && <p>Add an AI provider in Settings first.</p>}
          <div>
            <button
              type="button"
              className="primary"
              disabled={agents.length === 0}
              onClick={scan}
            >
              Choose folder
            </button>
          </div>
        </>
      );
    case "scanning":
      return <output className="empty">Looking for study material…</output>;
    case "review":
      return folderImport.scan.subjects.length === 0 ? (
        <NothingFound scan={folderImport.scan} />
      ) : (
        <ReviewForm scan={folderImport.scan} unticked={folderImport.unticked} />
      );
    case "adding":
      return <output className="empty">Adding files…</output>;
    default:
      return folderImport satisfies never;
  }
}

export function ImportPage() {
  return (
    <main className="page">
      <header>
        <h1>Auto import</h1>
      </header>
      <ImportStep />
    </main>
  );
}
