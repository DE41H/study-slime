# Graph Report - study-slime  (2026-12-22)

## Corpus Check
- 5 files · ~1,215 words
- Verdict: corpus is large enough that graph structure adds value.

## Summary
- 54 nodes · 86 edges · 7 communities (4 shown, 3 thin omitted)
- Extraction: 87% EXTRACTED · 13% INFERRED · 0% AMBIGUOUS · INFERRED: 11 edges (avg confidence: 0.86)
- Token cost: 0 input · 0 output

## Community Hubs (Navigation)
- Product, Team and Handout Input
- Project Rules
- Known-Concept Lessons and Mastery
- Claude API and Pilot
- README, Quizzes and Storage
- Agent Instructions and Graph
- PRD and Scope Changes

## God Nodes (most connected - your core abstractions)
1. `study-slime (Study App)` - 16 edges
2. `Claude API (student's own key)` - 10 edges
3. `Lessons Limited to Known Concepts` - 8 edges
4. `Mastery States (unknown / unverified / known)` - 6 edges
5. `Concept and Prerequisite Extraction` - 5 edges
6. `Local SQLite Database` - 5 edges
7. `I Don't Know This Term Flag` - 4 edges
8. `Course Handout (PDF)` - 4 edges
9. `Markdown Lesson Notes` - 4 edges
10. `Quiz Gate` - 4 edges

## Surprising Connections (you probably didn't know these)
- `Run Graphify with GRAPHIFY_OUT=graphify` --conceptually_related_to--> `Project Knowledge Graph (graphify/)`  [INFERRED]
  docs/RULES.md → AGENTS.md
- `Validate Claude Responses, Explicit Errors` --semantically_similar_to--> `Check Pass`  [INFERRED] [semantically similar]
  docs/RULES.md → docs/PRD.md
- `API Key Safety` --conceptually_related_to--> `Claude API (student's own key)`  [INFERRED]
  docs/RULES.md → docs/PRD.md
- `Validate Claude Responses, Explicit Errors` --conceptually_related_to--> `Claude API (student's own key)`  [INFERRED]
  docs/RULES.md → docs/PRD.md
- `Ask Before Dependencies, PRD Departures or Ambiguity` --references--> `study-slime PRD`  [EXTRACTED]
  docs/RULES.md → docs/PRD.md

## Hyperedges (group relationships)
- **Mastery Tracking Loop** — docs_prd_quiz_gate, docs_prd_already_know_this, docs_prd_mastery_states, docs_prd_unverified_concept_recap, docs_prd_known_concept_lessons [INFERRED 0.85]
- **Handout to Lesson Pipeline** — docs_prd_course_handout, docs_prd_concept_extraction, docs_prd_lesson_sequence, docs_prd_known_concept_lessons, docs_prd_check_pass [INFERRED 0.95]

## Communities (7 total, 3 thin omitted)

### Community 0 - "Product, Team and Handout Input"
Cohesion: 0.22
Nodes (11): CBC Demo, Concept and Prerequisite Extraction, Course Handout (PDF), Install Friction Risk, Prerequisite-Ordered Lesson Sequence, NotebookLM, Sreyash, study-slime (Study App) (+3 more)

### Community 2 - "Known-Concept Lessons and Mastery"
Cohesion: 0.28
Nodes (8): I Already Know This Marking, Claude Projects, Core Claim Metric (under 1 flag per lesson), In-Lesson Doubt Answering, Student Knowledge Graph, Mastery States (unknown / unverified / known), I Don't Know This Term Flag, Unverified Concept Recap

### Community 3 - "Claude API and Pilot"
Cohesion: 0.25
Nodes (7): API Cost Risk, 20-Tester BITS Pilot, Check Pass, Claude API (student's own key), LLMProvider Interface, Local Harness Adapter (Claude Code or Codex), Usage Success Metric

### Community 4 - "README, Quizzes and Storage"
Cohesion: 0.32
Nodes (7): BITS Pilani Students, Events Table (flags and quiz results), Markdown Lesson Notes, Quiz Gate, Local SQLite Database, Early Development Status, GPL-3.0-only License

## Knowledge Gaps
- **10 isolated node(s):** `Local Harness Adapter (Claude Code or Codex)`, `Usage Success Metric`, `CBC Demo`, `Install Friction Risk`, `NotebookLM` (+5 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 21 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **3 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `Project Rules` connect `Project Rules` to `Claude API and Pilot`, `Agent Instructions and Graph`, `PRD and Scope Changes`?**
  _High betweenness centrality (0.387) - this node is a cross-community bridge._
- **Are the 2 inferred relationships involving `Claude API (student's own key)` (e.g. with `API Key Safety` and `Validate Claude Responses, Explicit Errors`) actually correct?**
  _`Claude API (student's own key)` has 2 INFERRED edges - model-reasoned connections that need verification._
- **What connects `Local Harness Adapter (Claude Code or Codex)`, `Usage Success Metric`, `CBC Demo` to the rest of the system?**
  _10 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Why does `study-slime (Study App)` connect `Product, Team and Handout Input` to `Known-Concept Lessons and Mastery`, `Claude API and Pilot`, `README, Quizzes and Storage`, `PRD and Scope Changes`?**
  _High betweenness centrality (0.340) - this node is a cross-community bridge._
- **Are the 2 inferred relationships involving `Mastery States (unknown / unverified / known)` (e.g. with `I Already Know This Marking` and `Student Knowledge Graph`) actually correct?**
  _`Mastery States (unknown / unverified / known)` has 2 INFERRED edges - model-reasoned connections that need verification._
- **Why does `Claude API (student's own key)` connect `Claude API and Pilot` to `Product, Team and Handout Input`, `Known-Concept Lessons and Mastery`, `README, Quizzes and Storage`?**
  _High betweenness centrality (0.243) - this node is a cross-community bridge._