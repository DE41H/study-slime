import { KnowledgeGraph } from "./KnowledgeGraph";
import { useStudy } from "./useStudy";

export function GraphPage() {
  const { notes } = useStudy().state;

  return (
    <main className="graph-page">
      <h1>Knowledge graph</h1>
      {notes.length === 0 ? (
        <p className="empty">No notes yet.</p>
      ) : (
        <KnowledgeGraph notes={notes} />
      )}
    </main>
  );
}
