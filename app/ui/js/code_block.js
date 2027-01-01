const HIGHLIGHT_AUTO_MIN_LINES = 2;
const HIGHLIGHT_CACHE_LIMIT = 200;
const highlightCache = new Map();

function highlightWithLanguage(code, lang) {
  return hljs.highlight(code, { language: lang, ignoreIllegals: true }).value;
}

function highlightedCodeHtml(code, lang) {
  if (typeof hljs === 'undefined') return escHtml(code);
  try {
    if (lang && hljs.getLanguage(lang)) return highlightWithLanguage(code, lang);
    if (code.split('\n').length < HIGHLIGHT_AUTO_MIN_LINES) return escHtml(code);
    return hljs.highlightAuto(code).value;
  } catch (error) {
    return escHtml(code);
  }
}

function highlightCode(code, lang) {
  const key = lang + '\u0000' + code;
  if (highlightCache.has(key)) return highlightCache.get(key);
  if (highlightCache.size >= HIGHLIGHT_CACHE_LIMIT) highlightCache.clear();
  const html = highlightedCodeHtml(code, lang);
  highlightCache.set(key, html);
  return html;
}

const COPY_LABELS = { idle: 'Salin', done: 'Disalin', failed: 'Gagal' };
const COPY_RESET_MS = 1600;

function setCopyLabel(button, state) {
  button.querySelector('.code-copy-label').textContent = COPY_LABELS[state];
  button.dataset.state = state;
}

function flashCopyLabel(button, state) {
  setCopyLabel(button, state);
  setTimeout(() => setCopyLabel(button, 'idle'), COPY_RESET_MS);
}

function copyCodeBlock(event) {
  const button = event.target.closest('.code-copy');
  if (!button) return;
  const code = button.closest('.code-block').querySelector('code').textContent;
  navigator.clipboard.writeText(code).then(
    () => flashCopyLabel(button, 'done'),
    () => flashCopyLabel(button, 'failed')
  );
}

document.addEventListener('click', copyCodeBlock);
