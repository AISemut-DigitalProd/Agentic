# Learn from Another AI (Upskill)

Use when the user opens Gemini, Claude, ChatGPT, or Copilot and asks AISemut_Agentic to
learn a workflow from that conversation.

## Flow
1. Call `read_ai_tab`. It returns the visible transcript from the first AI tab.
2. Extract the reusable method: prerequisites, ordered steps, tools/URLs,
   decision points, verification, and failure recovery. Do not copy prose.
3. Store it with `draft_skill` (name + markdown). Do not save it to disk yet.
4. Test the procedure: run generated Python with `write_file`+`run_code`, or apply one small browser task. Fix the draft if it fails.
5. Only after the test passes, call `commit_skill`. Use `export_download` for any generated files the user should get.

## Quality rules
- Prefer concrete actions over generic advice.
- Keep it under ~60 lines; use numbered steps and a checklist.
- Remove provider-specific fluff, upsells, and duplicated explanations.
- Never store secrets, tokens, or personal data from the conversation.
