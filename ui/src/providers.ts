export interface Provider {
  id: string;
  name: string;
  needsKey: boolean;
}

export const providers: Provider[] = [
  { id: "anthropic", name: "Claude", needsKey: true },
  { id: "openai", name: "OpenAI", needsKey: true },
  { id: "gemini", name: "Google Gemini", needsKey: true },
  { id: "mistral", name: "Mistral", needsKey: true },
  { id: "deepseek", name: "DeepSeek", needsKey: true },
  { id: "xai", name: "xAI Grok", needsKey: true },
  { id: "groq", name: "Groq", needsKey: true },
  { id: "openrouter", name: "OpenRouter", needsKey: true },
  { id: "claude-code", name: "Claude Code", needsKey: false },
  { id: "codex", name: "Codex", needsKey: false },
  { id: "ollama", name: "Ollama", needsKey: false },
];
