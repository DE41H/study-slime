import { itemById } from "./library";
import { PageLink } from "./PageLink";
import { useStudy } from "./useStudy";

export function SubjectLink({ subjectId }: { subjectId: string }) {
  const { subjects } = useStudy().state;

  return (
    <PageLink to="subject" id={subjectId} className="subject-link">
      {itemById(subjects, subjectId).name}
    </PageLink>
  );
}
