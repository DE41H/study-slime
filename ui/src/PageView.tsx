import { ChatPage } from "./ChatPage";
import { GraphPage } from "./GraphPage";
import { NotePage } from "./NotePage";
import { ResourcePage } from "./ResourcePage";
import { SettingsPage } from "./SettingsPage";
import { StartPage } from "./StartPage";
import { isPageMissing } from "./study";
import { SubjectPage } from "./SubjectPage";
import { SubjectsPage } from "./SubjectsPage";
import { useStudy } from "./useStudy";

export function PageView() {
  const { state } = useStudy();
  const { page } = state;

  if (!state.isLoaded) {
    return <StartPage />;
  }
  if (isPageMissing(state)) {
    return (
      <main className="page">
        <p className="empty">This is no longer here.</p>
      </main>
    );
  }

  switch (page.name) {
    case "newSession":
    case "session":
      return <ChatPage />;
    case "subjects":
      return <SubjectsPage />;
    case "subject":
      return <SubjectPage key={page.id} />;
    case "note":
      return <NotePage key={page.id} />;
    case "resource":
      return <ResourcePage key={page.id} />;
    case "graph":
      return <GraphPage />;
    case "settings":
      return <SettingsPage />;
    default:
      return page.name satisfies never;
  }
}
