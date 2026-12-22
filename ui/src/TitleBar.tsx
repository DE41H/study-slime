import { useCallback } from "react";
import { Icon, type IconName } from "./Icon";

type WindowAction = "close" | "minimize" | "toggleMaximize";

declare global {
  interface Window {
    __TAURI__?: {
      window: { getCurrentWindow: () => Record<WindowAction, () => Promise<void>> };
    };
  }
}

const { __TAURI__: tauri } = window;

interface Control {
  action: WindowAction;
  label: string;
  icon: IconName;
}

const controls: Control[] = [
  { action: "minimize", label: "Minimise", icon: "minus" },
  { action: "toggleMaximize", label: "Maximise", icon: "square" },
  { action: "close", label: "Close", icon: "cross" },
];

function WindowControl({ action, label, icon }: Control) {
  const act = useCallback(() => {
    tauri?.window.getCurrentWindow()[action]().catch(reportError);
  }, [action]);

  return (
    <button
      type="button"
      className="icon-button"
      aria-label={label}
      title={label}
      onClick={act}
    >
      <Icon name={icon} />
    </button>
  );
}

export function TitleBar() {
  return (
    tauri && (
      <header className="title-bar" data-tauri-drag-region>
        <div className="title-bar-panel" data-tauri-drag-region>
          <span>StudySlime</span>
          {controls.map((control) => (
            <WindowControl key={control.action} {...control} />
          ))}
        </div>
      </header>
    )
  );
}
