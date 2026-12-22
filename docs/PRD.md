# study-slime

## Problem

University students often have to cover a large syllabus in little time. When they study with AI tools, they paste the same handouts and PDFs into chat after chat. The answers often use concepts the student hasn't learned yet, so the student skims past them or reprompts. Current tools remember files and facts, but not which concepts a student actually understands. Students waste time and end up with gaps.

## Users

- **Primary:** BITS Pilani students studying a technical course from its handout, especially before midsems and compres.
- **Later:** university students across India. The app is driven by the handout, not tied to one college.

## Solution (MVP)

A desktop app (Tauri) where a student:

- Uploads one course handout (PDF).
- Gets a lesson sequence, ordered so that prerequisites come first.
- Studies lesson by lesson. Each lesson uses only concepts the student already knows, or explains new ones first.
- Answers a few hard questions at the end of each lesson to mark its concepts as known. They can skip, which marks the concepts as "unverified".
- Can mark prerequisites as "I already know this".
- Gets Markdown notes for each lesson and can view their knowledge graph.
- Can click "I don't know this term" on any word in a lesson.

## Out of scope

- Mobile app
- Full Obsidian-style notes store
- Several courses linked in one graph
- Local harness adapter (Claude Code or Codex). This is a stretch goal; the MVP uses an API key.
- Spaced repetition and mastery that fades over time
- Accounts, sync, and sharing

## How it works

- **App:** Tauri desktop app with a React and TypeScript interface and a SQLite database stored locally, accessed through Diesel.
- **Data:** tables for handouts (extracted text), concepts, edges (prerequisite links), mastery (unknown / unverified / known), lessons, lesson concepts (what each lesson teaches), questions, notes, and events (flags and quiz results).
- **AI:** a small LLMProvider interface. The MVP uses the Claude API with the student's own key. Local harnesses can plug in later.
- **What Claude does:**
  - Pulls concepts and prerequisite links out of the handout
  - Writes lessons using only concepts marked known, plus the new concept itself
  - Runs a check pass that flags any concept the lesson uses that the student doesn't know yet
  - Writes and grades the quiz questions
  - Answers the student's doubts during a lesson
  - Writes the lesson notes
- **Unverified concepts:** if a lesson depends on an unverified concept, it adds a short recap first.

## Milestones (week by week)

Team: Sreyash and Yatharth Gupta, about 2 hours a day each during vacation, building with Claude Code.

- **Week 1:** Set up Tauri and SQLite. Build the LLMProvider interface with API-key support. Upload a handout PDF and extract its text.
- **Week 2:** Extract concepts and prerequisite links from the handout. Build a basic graph view.
- **Week 3:** Generate the lesson sequence in prerequisite order. Generate lessons limited to known concepts, with the check pass.
- **Week 4:** Add the quiz gate, mastery states, skip, and "I already know this".
- **Week 5:** Add notes for each lesson, the "I don't know this term" button with logging, and recaps for unverified concepts.
- **Week 6:** Test ourselves on 3 real BITS handouts. Improve the prompts. Build installers for Windows, Mac and Linux.
- **Week 7:** Pilot with 20 BITS testers.
- **Week 8:** Run the comparison with a plain Claude Project, fix issues, and prepare the CBC demo.

## Success metrics

- **Usage:** at least 10 of 20 testers use the app for 3 or more sessions within two weeks, without reminders.
- **Core claim:** on average, fewer than 1 "I don't know this term" flag per lesson. Also, testers report fewer unknown-concept moments than when they study the same chapter in a plain Claude Project.

## Risks and open questions

- **Thin handouts:** many BITS handouts list topics and textbook chapters, not the content itself. Concept extraction may be shallow. We may need students to also upload slides or textbook chapters.
- **The model breaking the rule:** Claude may still use concepts the student hasn't learned. The check pass reduces this but won't catch everything.
- **API cost:** testers may not have a Claude API key. Who pays during the pilot?
- **Time:** our hours will drop when the semester starts. Weeks 1–5 have to be done during vacation.
- **Competition:** Claude Projects and NotebookLM already keep uploaded files across sessions. Our only edge is tracking which concepts each student knows, and the demo has to show that clearly.
- **Install friction:** unsigned desktop apps show warnings on Mac and Windows.
- **Open question:** what is the CBC demo date? It sets our real deadline.
