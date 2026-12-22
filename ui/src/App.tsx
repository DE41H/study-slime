import { useEffect, useMemo, useReducer, useState } from "react";
import { appWindow } from "./backend";
import { PageView } from "./PageView";
import { Problem } from "./Problem";
import { Sidebar } from "./Sidebar";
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
      const stop = await closing;
      await stop?.();
      if (await actions.saveNotes()) {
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
      <PageView />
      <Problem />
      <TitleBar />
    </StudyContext>
  );
}
