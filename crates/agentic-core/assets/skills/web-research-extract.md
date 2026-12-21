# Web Research & Extraction

Goal: gather facts from the web and present them with sources.

## Flow
1. `open_tab` for sources; do not overwrite the user's working tab.
2. Extract with `eval_js` (`document.querySelectorAll`, `innerText`),
   limit output so it does not flood context.
3. Record URL + short quote for each claim. At least 2 independent sources.
4. Distinguish facts, opinions, and numbers that need verification.
5. Summarize in a table/list; link source URLs at the end.
6. Do not copy whole articles; paraphrase + short quotes.
