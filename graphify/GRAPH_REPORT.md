# Graph Report - study-slime  (2026-12-22)

## Corpus Check
- 20 files · ~1,891 words
- Verdict: corpus is large enough that graph structure adds value.

## Summary
- 186 nodes · 232 edges · 13 communities (10 shown, 3 thin omitted)
- Extraction: 92% EXTRACTED · 8% INFERRED · 0% AMBIGUOUS · INFERRED: 18 edges (avg confidence: 0.88)
- Token cost: 0 input · 0 output

## Community Hubs (Navigation)
- Study App Product and Lessons
- TypeScript Settings
- Frontend Packages
- Tauri Config and Icons
- Release Workflow Jobs
- Project Rules and Agent Instructions
- React Interface and Build
- Release Workflow Steps
- Development Scripts
- Window Permissions
- Rust Package

## God Nodes (most connected - your core abstractions)
1. `compilerOptions` - 25 edges
2. `study-slime (Study App)` - 17 edges
3. `Claude API (student's own key)` - 10 edges
4. `with` - 9 edges
5. `Tauri` - 8 edges
6. `Lessons Limited to Known Concepts` - 8 edges
7. `steps` - 7 edges
8. `Mastery States (unknown / unverified / known)` - 6 edges
9. `release` - 5 edges
10. `build` - 5 edges

## Surprising Connections (you probably didn't know these)
- `Default Tauri Icon (128x128)` --conceptually_related_to--> `Tauri`  [EXTRACTED]
  src/icons/128x128.png → docs/PRD.md
- `Default Tauri Icon (128x128@2x)` --conceptually_related_to--> `Tauri`  [EXTRACTED]
  src/icons/128x128@2x.png → docs/PRD.md
- `Default Tauri Icon (32x32)` --conceptually_related_to--> `Tauri`  [EXTRACTED]
  src/icons/32x32.png → docs/PRD.md
- `Release Process` --references--> `version`  [EXTRACTED]
  README.md → src/tauri.conf.json
- `Development Setup` --references--> `check`  [EXTRACTED]
  README.md → ui/package.json

## Import Cycles
- None detected.

## Hyperedges (group relationships)
- **Mastery Tracking Loop** — docs_prd_quiz_gate, docs_prd_already_know_this, docs_prd_mastery_states, docs_prd_unverified_concept_recap, docs_prd_known_concept_lessons [INFERRED 0.85]
- **Handout to Lesson Pipeline** — docs_prd_course_handout, docs_prd_concept_extraction, docs_prd_lesson_sequence, docs_prd_known_concept_lessons, docs_prd_check_pass [INFERRED 0.95]

## Communities (13 total, 3 thin omitted)

### Community 0 - "Study App Product and Lessons"
Cohesion: 0.10
Nodes (31): I Already Know This Marking, API Cost Risk, BITS Pilani Students, 20-Tester BITS Pilot, CBC Demo, Check Pass, Claude API (student's own key), Claude Projects (+23 more)

### Community 1 - "TypeScript Settings"
Cohesion: 0.07
Nodes (26): compilerOptions, allowUnreachableCode, allowUnusedLabels, erasableSyntaxOnly, exactOptionalPropertyTypes, isolatedModules, jsx, lib (+18 more)

### Community 2 - "Frontend Packages"
Cohesion: 0.14
Nodes (18): @tauri-apps/cli, @types/react, @types/react-dom, typescript, vite, @vitejs/plugin-react, devDependencies, @tauri-apps/cli@2.13.1 (+10 more)

### Community 3 - "Tauri Config and Icons"
Cohesion: 0.12
Nodes (18): Install Friction Risk, Tauri, Default Tauri Icon (128x128), Default Tauri Icon (128x128@2x), Default Tauri Icon (32x32), app, security, windows (+10 more)

### Community 4 - "Release Workflow Jobs"
Cohesion: 0.11
Nodes (18): args, platform, jobs, release, include, name, on, push (+10 more)

### Community 5 - "Project Rules and Agent Instructions"
Cohesion: 0.13
Nodes (3): Project Knowledge Graph (graphify/), study-slime PRD, Project Rules

### Community 6 - "React Interface and Build"
Cohesion: 0.14
Nodes (13): React and TypeScript Interface, react, react-dom, build, beforeBuildCommand, beforeDevCommand, devUrl, frontendDist (+5 more)

### Community 7 - "Release Workflow Steps"
Cohesion: 0.12
Nodes (16): GITHUB_TOKEN, steps, env, if, name, run, uses, with (+8 more)

### Community 8 - "Development Scripts"
Cohesion: 0.33
Nodes (6): Development Setup, scripts, build, check, dev, tauri

### Community 9 - "Window Permissions"
Cohesion: 0.33
Nodes (5): description, identifier, permissions, $schema, windows

## Knowledge Gaps
- **11 isolated node(s):** `study-slime`, `CBC Demo`, `Install Friction Risk`, `NotebookLM`, `Sreyash` (+6 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 97 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **3 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `Release Process` connect `Release Workflow Jobs` to `Study App Product and Lessons`?**
  _High betweenness centrality (0.225) - this node is a cross-community bridge._
- **Are the 2 inferred relationships involving `Claude API (student's own key)` (e.g. with `API Key Safety` and `Validate Claude Responses, Explicit Errors`) actually correct?**
  _`Claude API (student's own key)` has 2 INFERRED edges - model-reasoned connections that need verification._
- **What connects `study-slime`, `CBC Demo`, `Install Friction Risk` to the rest of the system?**
  _11 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `Study App Product and Lessons` be split into smaller, more focused modules?**
  _Cohesion score 0.10252100840336134 - nodes in this community are weakly interconnected._
- **Why does `release` connect `Release Workflow Jobs` to `Release Workflow Steps`?**
  _High betweenness centrality (0.189) - this node is a cross-community bridge._
- **Should `TypeScript Settings` be split into smaller, more focused modules?**
  _Cohesion score 0.07407407407407407 - nodes in this community are weakly interconnected._
- **Should `Frontend Packages` be split into smaller, more focused modules?**
  _Cohesion score 0.1368421052631579 - nodes in this community are weakly interconnected._