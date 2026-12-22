import logo from "../../src/icons/128x128.png";
import { Icon, type IconName } from "./Icon";
import { PageLink } from "./PageLink";
import type { PageName } from "./study";
import { useStudy } from "./useStudy";

const links: { to: PageName; icon: IconName; label: string }[] = [
  { to: "newSession", icon: "newChat", label: "New chat" },
  { to: "subjects", icon: "book", label: "Subjects" },
  { to: "graph", icon: "graph", label: "Knowledge graph" },
  { to: "import", icon: "import", label: "Auto import" },
  { to: "settings", icon: "settings", label: "Settings" },
];

function linkFor(page: PageName): PageName {
  switch (page) {
    case "graph":
    case "import":
    case "settings":
    case "newSession":
      return page;
    case "session":
      return "newSession";
    case "subjects":
    case "subject":
    case "note":
    case "resource":
      return "subjects";
    default:
      return page satisfies never;
  }
}

export function Sidebar() {
  const current = linkFor(useStudy().state.page.name);

  return (
    <nav className="sidebar" aria-label="Main" data-tauri-drag-region>
      <img src={logo} alt="StudySlime" />
      {links.map(({ to, icon, label }) => (
        <PageLink
          key={to}
          to={to}
          className="icon-button"
          label={label}
          isCurrent={to === current}
        >
          <Icon name={icon} />
        </PageLink>
      ))}
    </nav>
  );
}
