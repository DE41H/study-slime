import { type KeyboardEvent, type SubmitEvent, useCallback } from "react";
import { Icon } from "./Icon";
import { PageLink } from "./PageLink";
import { useAsk } from "./useAsk";
import { useStudy } from "./useStudy";

function sendOnEnter(event: KeyboardEvent<HTMLTextAreaElement>) {
  if (event.key === "Enter" && !event.shiftKey && !event.nativeEvent.isComposing) {
    event.preventDefault();
    event.currentTarget.form?.requestSubmit();
  }
}

async function sendText(
  field: HTMLTextAreaElement,
  ask: (question: string) => Promise<boolean>,
) {
  const { value } = field;
  const isAsked = await ask(value.trim());
  if (isAsked && field.value === value) {
    field.value = "";
  }
}

export function Composer() {
  const { state } = useStudy();
  const { ask, canAsk } = useAsk();
  const send = useCallback(
    (event: SubmitEvent<HTMLFormElement>) => {
      event.preventDefault();
      const field = event.currentTarget.elements.namedItem("question");
      if (canAsk && field instanceof HTMLTextAreaElement && field.value.trim() !== "") {
        void sendText(field, ask);
      }
    },
    [ask, canAsk],
  );

  return state.agents.length === 0 ? (
    <p className="empty">
      Add an AI provider in{" "}
      <PageLink to="settings" className="link">
        Settings
      </PageLink>{" "}
      to start chatting.
    </p>
  ) : (
    <form className="composer" onSubmit={send}>
      <textarea
        name="question"
        rows={1}
        required
        aria-label="Message"
        placeholder="Ask anything"
        onKeyDown={sendOnEnter}
      />
      <button
        type="submit"
        className="send"
        aria-label="Send"
        title="Send"
        disabled={!canAsk}
      >
        <Icon name="send" />
      </button>
    </form>
  );
}
