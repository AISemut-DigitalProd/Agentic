# Background Web Research (Without Disturbing the Active Tab)

Goal: research information in the background so the user's working tab stays
intact, focus stays on the page being viewed, and model context stays lean.

## Workflow (choose according to page type)
1. `web_search` for discovery: run several different queries, take the 3-6
   best URLs. Results are already direct URLs (DuckDuckGo redirects resolved),
   ready to use without opening a tab.
2. `web_extract` for articles, documentation, READMEs, JSON, or static HTML
   pages — fast, lightweight, returns title + text + list of citation links.
3. Background research only fetches public text documents and does not execute JavaScript.

## Rules
- DO NOT use `open_tab`/`navigate` for ordinary research; that disturbs the
  user's tab. Use `open_tab` ONLY if the user asks to see a site visually
  or interact (click/fill forms) on the page.
- Use public HTTP/S URLs without credentials. Responses are limited to 2 MiB.
- Do not copy whole articles; paraphrase + short quotes.
