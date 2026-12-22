import { useCallback } from "react";
import { AddNamed } from "./AddNamed";
import { Icon } from "./Icon";
import { PageLink } from "./PageLink";
import { useStudy } from "./useStudy";

export function SubjectsPage() {
  const { state, dispatch } = useStudy();
  const add = useCallback(
    (name: string) => {
      dispatch({ type: "addSubject", name });
    },
    [dispatch],
  );

  return (
    <main className="page">
      <header>
        <h1>Subjects</h1>
        <AddNamed label="Add subject" onAdd={add} />
      </header>
      {state.subjects.length === 0 && <p className="empty">No subjects yet.</p>}
      <ul>
        {state.subjects.map(({ id, name }) => (
          <li key={id}>
            <PageLink to="subject" id={id} className="row">
              <Icon name="book" />
              {name}
            </PageLink>
          </li>
        ))}
      </ul>
    </main>
  );
}
