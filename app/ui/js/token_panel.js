const TOKEN_UNITS = [
  { limit: 1e6, suffix: 'M' },
  { limit: 1e3, suffix: 'k' }
];
const TOKEN_DECIMALS = 1;
const TOKEN_DETAIL_LABELS = { input: 'Masuk', output: 'Keluar', cache: 'Cache' };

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

function renderTokenPanel() {
  const total = document.getElementById('tokTotal');
  const summary = document.getElementById('tokSummary');
  if (total) total.textContent = formatTokenCount(sessionTokens.input + sessionTokens.output);
  if (summary) summary.title = Object.entries(TOKEN_DETAIL_LABELS)
    .map(([key, label]) => label + ': ' + formatTokenCount(sessionTokens[key]))
    .join(' · ');
}

function resetSessionTokens() {
  sessionTokens = emptyTokenTotals();
  renderTokenPanel();
}

window.agentUsage = function (sample) {
  addTokenTotals(sessionTokens, sample);
  renderTokenPanel();
  noteLiveUsage(sample);
};

renderTokenPanel();
