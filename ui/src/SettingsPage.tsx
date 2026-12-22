import { type ChangeEvent, useCallback, useState } from "react";
import { AddDialog } from "./AddDialog";
import type { Agent } from "./library";
import { providers } from "./providers";
import { useStudy } from "./useStudy";

function agentDetail({ id, apiKey }: Agent): string {
  if (apiKey !== undefined) {
    return `API key ending in ${apiKey.slice(-4)}`;
  }
  return providers.some((provider) => provider.id === id)
    ? "Runs on this computer"
    : "Sample replies";
}

function AgentRow({ agent }: { agent: Agent }) {
  const { dispatch } = useStudy();
  const remove = useCallback(() => {
    dispatch({ type: "removeAgent", agentId: agent.id });
  }, [dispatch, agent.id]);

  return (
    <li className="agent">
      <span>
        {agent.name}
        <small>{agentDetail(agent)}</small>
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
        <label>
          API key
          <input type="password" name="apiKey" autoComplete="off" minLength={12} required />
        </label>
      ) : (
        <p>Runs on this computer. No API key needed.</p>
      )}
      {/* TEMPORARY, for display only: connecting a provider and storing its key safely are not built. */}
      <small>
        Sample replies only for now.
        {needsKey && " Your key is forgotten when the app closes."}
      </small>
    </>
  );
}

export function SettingsPage() {
  const { state, dispatch } = useStudy();
  const add = useCallback(
    (fields: FormData) => {
      const provider = providers.find(({ id }) => id === fields.get("provider"));
      const apiKey = fields.get("apiKey");
      if (provider) {
        const agent = { id: provider.id, name: provider.name };
        dispatch({
          type: "addAgent",
          agent: typeof apiKey === "string" ? { ...agent, apiKey: apiKey.trim() } : agent,
        });
      }
    },
    [dispatch],
  );

  return (
    <main className="page">
      <header>
        <h1>Settings</h1>
      </header>
      <section>
        <header>
          <h2>AI providers</h2>
          <AddDialog label="Add AI provider" onAdd={add}>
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
