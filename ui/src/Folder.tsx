import { type ReactNode, useCallback } from "react";
import { Icon, type IconName } from "./Icon";
import type { PageName } from "./study";
import { PageLink } from "./PageLink";
import { useStudy } from "./useStudy";

interface FolderProps {
  subjectId: string;
  name: string;
  icon: IconName;
  opens: PageName;
  items: { id: string; subjectId?: string | undefined; name: string }[];
  addControl: ReactNode;
}

export function Folder({
  subjectId,
  name,
  icon,
  opens,
  items,
  addControl,
}: FolderProps) {
  const { state, dispatch } = useStudy();
  const id = `${subjectId} ${name}`;
  const inSubject = items.filter((item) => item.subjectId === subjectId);
  const isOpen = !state.closedFolders.includes(id);
  const toggle = useCallback(() => {
    dispatch({ type: "toggleFolder", folder: id });
  }, [dispatch, id]);

  return (
    <section className="folder">
      <h2>
        <button type="button" className="row" aria-expanded={isOpen} onClick={toggle}>
          <Icon name="chevron" />
          {name}
          <small>{inSubject.length}</small>
        </button>
      </h2>
      {addControl}
      {isOpen && (
        <ul>
          {inSubject.map((item) => (
            <li key={item.id}>
              <PageLink to={opens} id={item.id} className="row">
                <Icon name={icon} />
                {item.name}
              </PageLink>
            </li>
          ))}
        </ul>
      )}
    </section>
  );
}
