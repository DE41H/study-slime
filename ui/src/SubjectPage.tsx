import { type ChangeEvent, useCallback, useMemo } from "react";
import { AddNamed } from "./AddNamed";
import { Folder } from "./Folder";
import { Icon } from "./Icon";
import { type Subject, itemById } from "./library";
import { PageLink } from "./PageLink";
import { useStudy } from "./useStudy";

function Resources({ subjectId }: { subjectId: string }) {
  const { state, dispatch } = useStudy();
  const add = useCallback(
    ({ target }: ChangeEvent<HTMLInputElement>) => {
      dispatch({ type: "addResources", subjectId, files: [...(target.files ?? [])] });
      target.value = "";
    },
    [dispatch, subjectId],
  );
  const addControl = useMemo(
    () => (
      <label className="icon-button upload" title="Add resources">
        <Icon name="plus" />
        <input type="file" multiple aria-label="Add resources" onChange={add} />
      </label>
    ),
    [add],
  );

  return (
    <Folder
      subjectId={subjectId}
      name="Resources"
      icon="file"
      opens="resource"
      items={state.resources}
      addControl={addControl}
    />
  );
}

function Notes({ subjectId }: { subjectId: string }) {
  const { state, dispatch } = useStudy();
  const add = useCallback(
    (name: string) => {
      dispatch({ type: "addNote", subjectId, name });
    },
    [dispatch, subjectId],
  );
  const addControl = useMemo(() => <AddNamed label="Add note" onAdd={add} />, [add]);

  return (
    <Folder
      subjectId={subjectId}
      name="Notes"
      icon="note"
      opens="note"
      items={state.notes}
      addControl={addControl}
    />
  );
}

function Sessions({ subjectId }: { subjectId: string }) {
  const { state } = useStudy();
  const addControl = useMemo(
    () => (
      <PageLink to="newSession" id={subjectId} className="icon-button" label="Start session">
        <Icon name="plus" />
      </PageLink>
    ),
    [subjectId],
  );

  return (
    <Folder
      subjectId={subjectId}
      name="Sessions"
      icon="chat"
      opens="session"
      items={state.sessions}
      addControl={addControl}
    />
  );
}

export function SubjectPage() {
  const { state } = useStudy();
  const { id, name }: Subject = itemById(state.subjects, state.page.id);

  return (
    <main className="page">
      <header>
        <h1>{name}</h1>
      </header>
      <Resources subjectId={id} />
      <Notes subjectId={id} />
      <Sessions subjectId={id} />
    </main>
  );
}
