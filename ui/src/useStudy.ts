import { type ActionDispatch, createContext, use } from "react";
import type { StudyAction, StudyState } from "./study";
import type { StudyActions } from "./StudyActions";

interface Study {
  state: StudyState;
  dispatch: ActionDispatch<[StudyAction]>;
  actions: StudyActions;
}

export const StudyContext = createContext<Study | undefined>(undefined);

export function useStudy(): Study {
  const study = use(StudyContext);
  if (!study) {
    throw new Error("useStudy needs a StudyContext above it");
  }
  return study;
}
