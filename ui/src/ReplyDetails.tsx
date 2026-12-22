import { CopyButton } from "./CopyButton";
import type { Exchange } from "./library";
import { SubjectLink } from "./SubjectLink";

export function ReplyDetails({ exchange }: { exchange: Exchange }) {
  const { answer, agentName, addedToSubjectId } = exchange;

  return (
    answer !== null && (
      <small>
        <CopyButton text={answer} />
        {agentName}
        {addedToSubjectId !== null && (
          <>
            , added to <SubjectLink subjectId={addedToSubjectId} />
          </>
        )}
      </small>
    )
  );
}
