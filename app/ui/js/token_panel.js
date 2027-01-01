const TOKEN_UNITS = [
  { limit: 1e6, suffix: 'M' },
  { limit: 1e3, suffix: 'k' }
];
const TOKEN_DECIMALS = 1;
const TOKEN_PANEL_FIELDS = { tokIn: 'input', tokOut: 'output', tokCache: 'cache', tokTotal: 'total' };

function emptyTokenTotals() {
  return { input: 0, output: 0, cache: 0 };
}

function formatTokenCount(value) {
  const unit = TOKEN_UNITS.find(candidate => value >= candidate.limit);
  if (!unit) return String(value);
  return (value / unit.limit).toFixed(TOKEN_DECIMALS).replace(/\.0$/, '') + unit.suffix;
}

function tokenCount(value) {
  const number = Number(value);
  return Number.isFinite(number) && number > 0 ? number : 0;
}

function addTokenTotals(totals, sample) {
  totals.input += tokenCount(sample?.input);
  totals.output += tokenCount(sample?.output);
  totals.cache += tokenCount(sample?.cache);
}

let sessionTokens = emptyTokenTotals();

function formatCacheWithRate(cache, input) {
  const base = formatTokenCount(cache);
  if (!input || !cache) return base;
  const pct = Math.round(Math.min(cache / input, 1) * 100);
  return base + ' (' + pct + '%)';
}

function renderTokenPanel() {
  const values = { ...sessionTokens, total: sessionTokens.input + sessionTokens.output };
  Object.entries(TOKEN_PANEL_FIELDS).forEach(([id, key]) => {
    const cell = document.getElementById(id);
    if (!cell) return;
    cell.textContent = key === 'cache'
      ? formatCacheWithRate(values.cache, values.input)
      : formatTokenCount(values[key]);
  });
}

function mountCompactButton() {
  const box = document.querySelector('.cx-tokens');
  if (!box || document.getElementById('agentCompactBtn')) return;
  const btn = document.createElement('button');
  btn.id = 'agentCompactBtn';
  btn.type = 'button';
  btn.className = 'cx-compact-btn';
  btn.textContent = 'Compact context';
  btn.title = 'Compress older tool outputs & conversation history to save tokens';
  btn.onclick = () => send({ op: 'agentCompact' });
  box.after(btn);
}

function resetSessionTokens() {
  sessionTokens = emptyTokenTotals();
  renderTokenPanel();
}

function setSessionTokens(totals) {
  if (!totals || typeof totals !== 'object') return;
  sessionTokens = {
    input: tokenCount(totals.input),
    output: tokenCount(totals.output),
    cache: tokenCount(totals.cache)
  };
  renderTokenPanel();
}

window.agentUsage = function (sample) {
  addTokenTotals(sessionTokens, sample);
  renderTokenPanel();
  noteLiveUsage(sample);
};

renderTokenPanel();
mountCompactButton();
