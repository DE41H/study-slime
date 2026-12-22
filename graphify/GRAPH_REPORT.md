# Graph Report - study-slime  (2026-12-22)

## Corpus Check
- Corpus is ~968 words - fits in a single context window. You may not need a graph.

## Summary
- 48 nodes · 66 edges · 8 communities (6 shown, 2 thin omitted)
- Extraction: 85% EXTRACTED · 15% INFERRED · 0% AMBIGUOUS · INFERRED: 10 edges (avg confidence: 0.85)
- Token cost: 68,781 input · 0 output

## Community Hubs (Navigation)
- Project Rules
- Claude API and Pilot
- Product, Team and Platform
- Known-Concept Lessons
- Handout to Lesson Sequence
- Quiz, Notes and Storage
- Mastery and Knowledge Graph

## God Nodes (most connected - your core abstractions)
1. `Scaffold (Study App)` - 15 edges
2. `Claude API (student's own key)` - 9 edges
3. `Lessons Limited to Known Concepts` - 8 edges
4. `Mastery States (unknown / unverified / known)` - 6 edges
5. `Concept and Prerequisite Extraction` - 5 edges
6. `Local SQLite Database` - 4 edges
7. `Course Handout (PDF)` - 3 edges
8. `Quiz Gate` - 3 edges
9. `I Don't Know This Term Flag` - 3 edges
10. `Markdown Lesson Notes` - 3 edges

## Surprising Connections (you probably didn't know these)
- `API Key Safety` --conceptually_related_to--> `Claude API (student's own key)`  [INFERRED]
  docs/RULES.md → docs/PRD.md
- `Validate Claude Responses, Explicit Errors` --semantically_similar_to--> `Check Pass`  [INFERRED] [semantically similar]
  docs/RULES.md → docs/PRD.md
- `Validate Claude Responses, Explicit Errors` --conceptually_related_to--> `Claude API (student's own key)`  [INFERRED]
  docs/RULES.md → docs/PRD.md
- `Ask Before Dependencies, PRD Departures or Ambiguity` --references--> `Scaffold PRD`  [EXTRACTED]
  docs/RULES.md → docs/PRD.md

## Hyperedges (group relationships)
- **Handout to Lesson Pipeline** — docs_prd_course_handout, docs_prd_concept_extraction, docs_prd_lesson_sequence, docs_prd_known_concept_lessons, docs_prd_check_pass [INFERRED 0.95]
- **Mastery Tracking Loop** — docs_prd_quiz_gate, docs_prd_already_know_this, docs_prd_mastery_states, docs_prd_unverified_concept_recap, docs_prd_known_concept_lessons [INFERRED 0.85]

## Communities (8 total, 2 thin omitted)

### Community 1 - "Claude API and Pilot"
Cohesion: 0.25
Nodes (7): API Cost Risk, 20-Tester BITS Pilot, Check Pass, Claude API (student's own key), LLMProvider Interface, Local Harness Adapter (Claude Code or Codex), Usage Success Metric

### Community 2 - "Product, Team and Platform"
Cohesion: 0.25
Nodes (8): BITS Pilani Students, CBC Demo, Install Friction Risk, NotebookLM, Scaffold (Study App), Sreyash, Tauri, Yatharth Gupta

### Community 3 - "Known-Concept Lessons"
Cohesion: 0.40
Nodes (5): Claude Projects, Core Claim Metric (under 1 flag per lesson), In-Lesson Doubt Answering, I Don't Know This Term Flag, Unverified Concept Recap

### Community 4 - "Handout to Lesson Sequence"
Cohesion: 0.67
Nodes (4): Concept and Prerequisite Extraction, Course Handout (PDF), Prerequisite-Ordered Lesson Sequence, Thin Handouts Risk

### Community 5 - "Quiz, Notes and Storage"
Cohesion: 0.50
Nodes (4): Events Table (flags and quiz results), Markdown Lesson Notes, Quiz Gate, Local SQLite Database

### Community 6 - "Mastery and Knowledge Graph"
Cohesion: 0.67
Nodes (3): I Already Know This Marking, Student Knowledge Graph, Mastery States (unknown / unverified / known)

## Knowledge Gaps
- **9 isolated node(s):** `BITS Pilani Students`, `I Already Know This Marking`, `Local Harness Adapter (Claude Code or Codex)`, `Sreyash`, `Yatharth Gupta` (+4 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 20 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **2 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `Scaffold (Study App)` connect `Product, Team and Platform` to `Project Rules`, `Claude API and Pilot`, `Known-Concept Lessons`, `Handout to Lesson Sequence`, `Quiz, Notes and Storage`, `Mastery and Knowledge Graph`?**
  _High betweenness centrality (0.431) - this node is a cross-community bridge._
- **Are the 2 inferred relationships involving `Claude API (student's own key)` (e.g. with `API Key Safety` and `Validate Claude Responses, Explicit Errors`) actually correct?**
  _`Claude API (student's own key)` has 2 INFERRED edges - model-reasoned connections that need verification._
- **What connects `BITS Pilani Students`, `I Already Know This Marking`, `Local Harness Adapter (Claude Code or Codex)` to the rest of the system?**
  _9 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Why does `Project Rules` connect `Project Rules` to `Claude API and Pilot`?**
  _High betweenness centrality (0.342) - this node is a cross-community bridge._
- **Are the 2 inferred relationships involving `Mastery States (unknown / unverified / known)` (e.g. with `I Already Know This Marking` and `Student Knowledge Graph`) actually correct?**
  _`Mastery States (unknown / unverified / known)` has 2 INFERRED edges - model-reasoned connections that need verification._
- **Why does `Claude API (student's own key)` connect `Claude API and Pilot` to `Known-Concept Lessons`, `Handout to Lesson Sequence`, `Quiz, Notes and Storage`?**
  _High betweenness centrality (0.238) - this node is a cross-community bridge._