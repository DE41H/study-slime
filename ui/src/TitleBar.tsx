import { useCallback } from "react";
import { type WindowAction, appWindow, messageOf } from "./backend";
import { Icon, type IconName } from "./Icon";
import { useStudy } from "./useStudy";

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
  const { actions } = useStudy();
  const act = useCallback(() => {
    appWindow?.[action]().catch((error: unknown) => {
      actions.report(messageOf(error));
    });
  }, [action, actions]);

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
    appWindow && (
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
