import { type ChangeEvent, useCallback, useState } from "react";
import { AddDialog } from "./AddDialog";
import type { Agent } from "./library";
import { useStudy } from "./useStudy";

function AgentRow({ agent }: { agent: Agent }) {
  const { actions } = useStudy();
  const remove = useCallback(() => {
    void actions.removeAgent(agent.id);
  }, [actions, agent.id]);

  return (
    <li className="agent">
      <span>
        {agent.name}
        <small>
          {agent.keyEnding === null
            ? "Runs on this computer"
            : `API key ending in ${agent.keyEnding}`}
        </small>
      </span>
      <button
        type="button"
        className="minor"
        aria-label={`Remove ${agent.name}`}
        onClick={remove}
      >
        Remove
      </button>
    </li>
  );
}

function ProviderFields() {
  const { providers } = useStudy().state;
  const [providerId, setProviderId] = useState(providers[0]?.id);
  const choose = useCallback(({ target }: ChangeEvent<HTMLSelectElement>) => {
    setProviderId(target.value);
  }, []);
  const needsKey = providers.find(({ id }) => id === providerId)?.needsKey === true;

  return (
    <>
      <label>
        Provider
        <select name="provider" value={providerId} onChange={choose}>
          {providers.map(({ id, name }) => (
            <option key={id} value={id}>
              {name}
            </option>
          ))}
        </select>
      </label>
      {needsKey ? (
        <>
          <label>
            API key
            <input type="password" name="apiKey" autoComplete="off" minLength={12} required />
          </label>
          <small>Your key is kept in this computer’s system keychain.</small>
        </>
      ) : (
        <p>Runs on this computer. No API key needed.</p>
      )}
    </>
  );
}

export function SettingsPage() {
  const { state, actions } = useStudy();
  const add = useCallback(
    async (fields: FormData) => {
      const providerId = fields.get("provider");
      const apiKey = fields.get("apiKey");
      if (typeof providerId !== "string") {
        throw new TypeError("Choose a provider.");
      }
      await actions.addAgent(
        providerId,
        typeof apiKey === "string" ? apiKey.trim() : null,
      );
    },
    [actions],
  );

  return (
    <main className="page">
      <header>
        <h1>Settings</h1>
      </header>
      <section>
        <header>
          <h2>AI providers</h2>
          <AddDialog label="Add AI provider" busyLabel="Checking…" onAdd={add}>
            <ProviderFields />
          </AddDialog>
        </header>
        {state.agents.length === 0 && <p className="empty">No providers yet.</p>}
        <ul>
          {state.agents.map((agent) => (
            <AgentRow key={agent.id} agent={agent} />
          ))}
        </ul>
      </section>
    </main>
  );
}
