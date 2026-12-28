const LLM_CATALOG_LIMIT = 50;
const LLM_CATALOG_DEBOUNCE_MS = 300;
const LLM_TOKENS_PER_K = 1000;
const LLM_CATALOG_COPIED = 'ID model disalin: ';
const LLM_CATALOG_COPY_FAILED = 'ID model gagal disalin.';

let llmCatalogList = null;
let llmCatalogTimer = 0;

function llmCatalogRequest(query, refresh) {
  send({ op: 'llmModelCatalog', query, limit: LLM_CATALOG_LIMIT, refresh: Boolean(refresh) });
}

function llmCatalogSetup(host) {
  const card = pgCard('Katalog model', 'Data dari models.dev: ukuran konteks dan harga per juta token.');
  const search = pgInput('search', 'Cari model, misalnya claude atau qwen');
  search.oninput = () => {
    clearTimeout(llmCatalogTimer);
    llmCatalogTimer = setTimeout(() => llmCatalogRequest(search.value.trim(), false), LLM_CATALOG_DEBOUNCE_MS);
  };
  const row = pgEl('div', 'hb-add');
  row.append(search, pgButton('Muat ulang', 'secondary', () => llmCatalogRequest(search.value.trim(), true), 'refresh'));
  llmCatalogList = pgEl('div', 'pg-stack-list');
  card.append(row, llmCatalogList);
  host.append(card);
}

function llmCatalogPrice(model) {
  if (model.inputUsdPerMtok == null) return 'harga tidak diketahui';
  return '$' + model.inputUsdPerMtok + ' masuk · $' + model.outputUsdPerMtok + ' keluar';
}

function llmCatalogCopyId(model) {
  navigator.clipboard.writeText(model.id).then(
    () => pgToast(LLM_CATALOG_COPIED + model.id, 'ok'),
    () => pgToast(LLM_CATALOG_COPY_FAILED, 'danger')
  );
}

function llmCatalogRow(model) {
  const context = model.contextWindow ? Math.round(model.contextWindow / LLM_TOKENS_PER_K) + 'K konteks' : 'konteks ?';
  const copy = pgIconButton('note', 'Salin ID model untuk Pengaturan', () => llmCatalogCopyId(model));
  return pgRow(model.name || model.id, model.provider + ' · ' + context + ' · ' + llmCatalogPrice(model), [copy], 'layers');
}

pgListen('llmCatalog', payload => {
  if (!llmCatalogList || !payload) return;
  if (payload.ok === false) {
    llmCatalogList.replaceChildren(pgEmpty('Katalog tidak tersedia', payload.error || 'models.dev tidak bisa dijangkau.', 'globe'));
    return;
  }
  const models = payload.models || [];
  llmCatalogList.replaceChildren(...(models.length ? models.map(llmCatalogRow) : [pgEmpty('Tidak ada model yang cocok', 'Coba kata kunci lain.', 'search')]));
});
