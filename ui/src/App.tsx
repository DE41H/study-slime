import { useEffect, useMemo, useReducer, useState } from "react";
import { appWindow } from "./backend";
import { PageView } from "./PageView";
import { Problem } from "./Problem";
import { Sidebar } from "./Sidebar";
import { StartPage } from "./StartPage";
import { startingStudy, updateStudy } from "./study";
import { StudyActions } from "./StudyActions";
import { TitleBar } from "./TitleBar";
import { StudyContext } from "./useStudy";

export default function App() {
  const [state, dispatch] = useReducer(updateStudy, startingStudy);
  const [actions] = useState(() => new StudyActions(dispatch));
  const study = useMemo(() => ({ state, dispatch, actions }), [state, actions]);
  useEffect(() => {
    void actions.reload();
    const closing = appWindow?.onCloseRequested(async (event) => {
      event.preventDefault();
      if (await actions.saveNotes()) {
        const stop = await closing;
        await stop?.();
        await appWindow?.close();
      }
    });
    return () => {
      void closing?.then(async (stop) => stop());
    };
  }, [actions]);

  return (
    <StudyContext value={study}>
      <Sidebar />
      {state.isLoaded ? <PageView /> : <StartPage />}
      <Problem />
      <TitleBar />
    </StudyContext>
  );
}
