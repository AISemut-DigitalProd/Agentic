const STEP_PILL_MAX_CHARS = 76;
const STEP_PILL_CUT_CHARS = 74;
const NAVIGATE_PREFIX = '→ navigate ';
const BROWSER_TAG = 'Browser';
const LEADING_GLYPH = /^\S+\s*/;
const ERROR_PATTERN = /error:|failed|^gagal\s/i;
const LEADING_FAILURE_WORD = /^gagal\s+/i;
const PERMISSION_MARK = '🔐 ';
const PERMISSION_LABEL_END = ': ';

const ACTION_VERBS = {
  click: ['Mengeklik', 'click'],
  type: ['Mengetik', 'edit'],
  press: ['Menekan tombol', 'term'],
  scroll: ['Menggulir', 'browser'],
  wait: ['Menunggu', 'think'],
  extract: ['Mengambil data', 'search'],
  read_page: ['Membaca halaman', 'think'],
  inspect_visual: ['Memeriksa tampilan', 'think'],
  batch: ['Menjalankan batch', 'term'],
  open_tab: ['Membuka tab', 'browser'],
  switch_tab: ['Berpindah tab', 'browser'],
  close_tab: ['Menutup tab', 'browser'],
  assert: ['Memverifikasi', 'ok'],
  eval: ['Menjalankan skrip', 'term'],
  run_js: ['Menjalankan skrip', 'term'],
  web_search: ['Mencari di web', 'search'],
  web_extract: ['Membaca', 'browser']
};

const GLYPH_RULES = [
  { prefixes: ['💭 '], kind: 'think', verb: 'Menganalisis' },
  { prefixes: ['🔎 '], kind: 'search', verb: 'Memeriksa' },
  { prefixes: ['📑 ', '🪟 '], kind: 'browser', verb: BROWSER_TAG, badge: BROWSER_TAG },
  { prefixes: ['🤝 '], kind: 'plug', verb: 'Sub-agen' },
  { prefixes: ['✔ '], kind: 'ok', verb: 'Selesai' },
  { prefixes: ['⛔ '], kind: 'warn', verb: 'Dijeda' }
];

const TRAILING_GLYPH_RULES = [
  { prefixes: ['💡 '], kind: 'note', verb: 'Tips' },
  { prefixes: ['ℹ '], kind: 'note', verb: 'Info' },
  { prefixes: ['🤖 '], kind: 'think', verb: 'Model' }
];

const WARN_VERBS = { '⏸ ': 'Dijeda', '↻ ': 'Mencoba ulang', '⏱ ': 'Batas', '⚠ ': 'Peringatan' };
const WARN_PREFIXES = Object.keys(WARN_VERBS);

function emptyStep() {
  return { kind: 'term', verb: '', desc: '', pill: '', badge: '', diffAdd: '', diffDel: '', raw: '' };
}

function setStepPill(out, text) {
  if (text.length > STEP_PILL_MAX_CHARS) {
    out.pill = text.slice(0, STEP_PILL_CUT_CHARS) + '…';
    out.raw = text;
  } else {
    out.pill = text;
  }
}

function startsWithAny(text, prefixes) {
  return prefixes.some(prefix => text.startsWith(prefix));
}

function parseMemorySearch(out, s) {
  out.kind = 'search';
  out.verb = 'Mencari memori';
  const parts = s.replace(/^🔎\s*memory_search\s*/, '').split('→');
  out.pill = (parts[0] || '').replace(/[“”"]/g, '').trim();
  if (parts[1]) out.desc = parts[1].trim();
}

function parseAction(out, s) {
  const rest = s.slice(2).trim();
  const split = rest.indexOf(' ');
  const action = split > 0 ? rest.slice(0, split) : rest;
  const arg = split > 0 ? rest.slice(split + 1).trim() : '';
  const known = ACTION_VERBS[action.toLowerCase()];
  out.verb = known ? known[0] : 'Menjalankan ' + action;
  out.kind = known ? known[1] : 'term';
  if (arg) setStepPill(out, arg);
}

function parseNavigation(out, s) {
  out.kind = 'browser';
  out.badge = BROWSER_TAG;
  if (s === '→ back') {
    out.verb = 'Kembali';
    return;
  }
  out.verb = 'Membuka';
  out.pill = s.slice(NAVIGATE_PREFIX.length).trim();
}

function parsePermission(out, s) {
  out.kind = 'warn';
  out.verb = 'Minta izin';
  const labelEnd = s.indexOf(PERMISSION_LABEL_END);
  setStepPill(out, labelEnd < 0 ? s.slice(PERMISSION_MARK.length) : s.slice(labelEnd + PERMISSION_LABEL_END.length));
}

function parseFailure(out, s) {
  out.kind = 'err';
  out.verb = s.startsWith('■ ') ? 'Dihentikan' : 'Gagal';
  out.desc = s.replace(/^[✕■]\s*/, '').replace(LEADING_FAILURE_WORD, '');
}

function parseWarning(out, s) {
  const prefix = WARN_PREFIXES.find(candidate => s.startsWith(candidate));
  out.kind = 'warn';
  out.verb = WARN_VERBS[prefix];
  out.desc = s.slice(2).trim();
}

function parseGlyphRule(out, s, rule) {
  out.kind = rule.kind;
  out.verb = rule.verb;
  out.badge = rule.badge || '';
  out.desc = s.replace(LEADING_GLYPH, '').trim();
}

const BACKGROUND_FETCH_RULES = [
  { prefix: '🌐 web_search', kind: 'search', verb: 'Mencari di web' },
  { prefix: '📄 web_extract', kind: 'browser', verb: 'Membaca' }
];

function parseBackgroundFetch(out, s) {
  const rule = BACKGROUND_FETCH_RULES.find(candidate => s.startsWith(candidate.prefix));
  if (!rule) return false;
  Object.assign(out, { kind: rule.kind, verb: rule.verb });
  setStepPill(out, s.slice(s.indexOf(':') + 1).trim());
  return true;
}

function parseSpecialLine(out, s, rawLine) {
  if (parseBackgroundFetch(out, s)) return true;
  if (s.startsWith('📝 Note:')) {
    Object.assign(out, { kind: 'note', verb: 'Catatan disimpan', desc: s.slice(8).trim() });
  } else if (s.startsWith('🔎 memory_search')) {
    parseMemorySearch(out, s);
  } else if (s.startsWith(NAVIGATE_PREFIX) || s === '→ back') {
    parseNavigation(out, s);
  } else if (s.startsWith('→ ')) {
    parseAction(out, s);
  } else if (s.startsWith('↳ ') || rawLine.startsWith('  ↳ ')) {
    out.verb = 'Keluaran';
    setStepPill(out, s.replace(/^↳\s*/, ''));
  } else if (s.startsWith(PERMISSION_MARK)) {
    parsePermission(out, s);
  } else if (s.startsWith('🔌 mcp ')) {
    Object.assign(out, { kind: 'plug', verb: 'Memanggil MCP', pill: s.slice(7).trim() });
  } else if (s.startsWith('Rust helper:')) {
    Object.assign(out, { verb: 'Rust helper', pill: s.slice(12).trim() });
  } else {
    return false;
  }
  return true;
}

function findGlyphRule(rules, s) {
  return rules.find(candidate => startsWithAny(s, candidate.prefixes));
}

function parseGenericLine(out, s) {
  const leading = findGlyphRule(GLYPH_RULES, s);
  const trailing = findGlyphRule(TRAILING_GLYPH_RULES, s);
  if (leading) parseGlyphRule(out, s, leading);
  else if (startsWithAny(s, ['✕ ', '■ ']) || ERROR_PATTERN.test(s)) parseFailure(out, s);
  else if (startsWithAny(s, WARN_PREFIXES)) parseWarning(out, s);
  else if (trailing) parseGlyphRule(out, s, trailing);
  else out.desc = s;
}

function parseAgentStepLine(rawLine) {
  const s = String(rawLine || '').trim();
  const out = emptyStep();
  const diff = s.match(/(\+\d+)\s+(-\d+)/);
  if (diff) {
    out.diffAdd = diff[1];
    out.diffDel = diff[2];
  }
  if (parseSpecialLine(out, s, String(rawLine || '')) || parseToolCall(out, s)) return out;
  parseGenericLine(out, s);
  return out;
}
