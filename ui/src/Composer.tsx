import { type KeyboardEvent, type SubmitEvent, useCallback } from "react";
import { Icon } from "./Icon";
import { PageLink } from "./PageLink";
import { useStudy } from "./useStudy";

function sendOnEnter(event: KeyboardEvent<HTMLTextAreaElement>) {
  if (event.key === "Enter" && !event.shiftKey && !event.nativeEvent.isComposing) {
    event.preventDefault();
    event.currentTarget.form?.requestSubmit();
  }
}

export function Composer() {
  const { state, dispatch } = useStudy();
  const ask = useCallback(
    (event: SubmitEvent<HTMLFormElement>) => {
      event.preventDefault();
      const question = new FormData(event.currentTarget).get("question");
      if (typeof question === "string" && question.trim() !== "") {
        event.currentTarget.reset();
        dispatch({ type: "ask", question: question.trim() });
      }
    },
    [dispatch],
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
    <form className="composer" onSubmit={ask}>
      <textarea
        name="question"
        rows={1}
        required
        aria-label="Message"
        placeholder="Ask anything"
        onKeyDown={sendOnEnter}
      />
      <button type="submit" className="send" aria-label="Send" title="Send">
        <Icon name="send" />
      </button>
    </form>
  );
}
