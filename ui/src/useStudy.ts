import { type ActionDispatch, createContext, use } from "react";
import type { StudyAction, StudyState } from "./study";

interface Study {
  state: StudyState;
  dispatch: ActionDispatch<[StudyAction]>;
}

export const StudyContext = createContext<Study | undefined>(undefined);

export function useStudy(): Study {
  const study = use(StudyContext);
  if (!study) {
    throw new Error("useStudy needs a StudyContext above it");
  }
  return study;
}
