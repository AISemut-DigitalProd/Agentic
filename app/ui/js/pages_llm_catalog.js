const LLM_CATALOG_LIMIT = 50;
const LLM_CATALOG_DEBOUNCE_MS = 300;
const LLM_TOKENS_PER_K = 1000;
const LLM_CATALOG_COPIED = 'Copied model ID: ';
const LLM_CATALOG_COPY_FAILED = 'Failed to copy model ID.';

let llmCatalogList = null;
let llmCatalogTimer = 0;

function llmCatalogRequest(query, refresh) {
  send({ op: 'llmModelCatalog', query, limit: LLM_CATALOG_LIMIT, refresh: Boolean(refresh) });
}

function llmCatalogSetup(host) {
  const card = pgCard('Model catalog', 'Data from models.dev: context size and price per million tokens.');
  const search = pgInput('search', 'Search models, e.g. claude or qwen');
  search.oninput = () => {
    clearTimeout(llmCatalogTimer);
    llmCatalogTimer = setTimeout(() => llmCatalogRequest(search.value.trim(), false), LLM_CATALOG_DEBOUNCE_MS);
  };
  const row = pgEl('div', 'hb-add');
  row.append(search, pgButton('Reload', 'secondary', () => llmCatalogRequest(search.value.trim(), true), 'refresh'));
  llmCatalogList = pgEl('div', 'pg-stack-list');
  card.append(row, llmCatalogList);
  host.append(card);
}

function llmCatalogPrice(model) {
  if (model.inputUsdPerMtok == null) return 'unknown pricing';
  return '$' + model.inputUsdPerMtok + ' in · $' + model.outputUsdPerMtok + ' out';
}

function llmCatalogCopyId(model) {
  navigator.clipboard.writeText(model.id).then(
    () => pgToast(LLM_CATALOG_COPIED + model.id, 'ok'),
    () => pgToast(LLM_CATALOG_COPY_FAILED, 'danger')
  );
}

function llmCatalogRow(model) {
  const context = model.contextWindow ? Math.round(model.contextWindow / LLM_TOKENS_PER_K) + 'K konteks' : 'konteks ?';
  const copy = pgIconButton('note', 'Copy model ID for Settings', () => llmCatalogCopyId(model));
  return pgRow(model.name || model.id, model.provider + ' · ' + context + ' · ' + llmCatalogPrice(model), [copy], 'layers');
}

pgListen('llmCatalog', payload => {
  if (!llmCatalogList || !payload) return;
  if (payload.ok === false) {
    llmCatalogList.replaceChildren(pgEmpty('Catalog unavailable', payload.error || 'models.dev could not be reached.', 'globe'));
    return;
  }
  const models = payload.models || [];
  llmCatalogList.replaceChildren(...(models.length ? models.map(llmCatalogRow) : [pgEmpty('No matching models', 'Try another keyword.', 'search')]));
});
