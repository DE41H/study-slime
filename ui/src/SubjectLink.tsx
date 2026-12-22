import { PageLink } from "./PageLink";
import { useStudy } from "./useStudy";

export function SubjectLink({ subjectId }: { subjectId: number }) {
  const { subjects } = useStudy().state;

  return (
    <PageLink to="subject" id={subjectId} className="subject-link">
      {subjects.find(({ id }) => id === subjectId)?.name}
    </PageLink>
  );
}
