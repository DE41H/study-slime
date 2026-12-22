import { useMemo, useReducer } from "react";
import { PageView } from "./PageView";
import { Sidebar } from "./Sidebar";
import { startStudy, updateStudy } from "./study";
import { TitleBar } from "./TitleBar";
import { StudyContext } from "./useStudy";

export default function App() {
  const [state, dispatch] = useReducer(updateStudy, undefined, startStudy);
  const study = useMemo(() => ({ state, dispatch }), [state]);

  return (
    <StudyContext value={study}>
      <Sidebar />
      <PageView />
      <TitleBar />
    </StudyContext>
  );
}
