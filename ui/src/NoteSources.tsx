import { Icon } from "./Icon";
import { PageLink } from "./PageLink";
import { useStudy } from "./useStudy";

export function NoteSources({ noteId }: { noteId: number }) {
  const { noteResources, resources } = useStudy().state;
  const ids = new Set(
    noteResources
      .filter((link) => link.noteId === noteId)
      .map(({ resourceId }) => resourceId),
  );
  if (ids.size === 0) {
    return null;
  }
  return (
    <nav className="note-sources" aria-label="Made from">
      {resources
        .filter(({ id }) => ids.has(id))
        .map(({ id, name }) => (
          <PageLink key={id} to="resource" id={id} className="row">
            <Icon name="file" />
            {name}
          </PageLink>
        ))}
    </nav>
  );
}
