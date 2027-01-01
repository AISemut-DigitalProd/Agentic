const IDE_LANG_LABELS = {
  rust: 'Rust', typescript: 'TypeScript', javascript: 'JavaScript', python: 'Python',
  json: 'JSON', toml: 'TOML', yaml: 'YAML', markdown: 'Markdown', html: 'HTML',
  css: 'CSS', shell: 'Shell', sql: 'SQL', go: 'Go', swift: 'Swift', text: 'Plain Text'
};

const IDE_THEMES = [
  { id: 'tokyo-night', label: 'Tokyo Night', mode: 'dark' },
  { id: 'dracula', label: 'Dracula', mode: 'dark' },
  { id: 'monokai', label: 'Monokai', mode: 'dark' },
  { id: 'one-dark', label: 'One Dark', mode: 'dark' },
  { id: 'github-dark', label: 'GitHub Dark', mode: 'dark' },
  { id: 'catppuccin-latte', label: 'Catppuccin Latte', mode: 'light' },
  { id: 'solarized-dark', label: 'Solarized Dark', mode: 'dark' }
];

const IDE_THEME_STORAGE_KEY = 'mochiagent.ideTheme';

function ideGetThemeMeta(id) {
  return IDE_THEMES.find(t => t.id === id) || IDE_THEMES[0];
}

function ideGetTheme() {
  try {
    const saved = window.localStorage?.getItem(IDE_THEME_STORAGE_KEY);
    if (saved && IDE_THEMES.some(t => t.id === saved)) return saved;
  } catch (_) {}
  return IDE_THEMES[0].id;
}

function ideSetTheme(id) {
  const meta = ideGetThemeMeta(id);
  try {
    window.localStorage?.setItem(IDE_THEME_STORAGE_KEY, meta.id);
  } catch (_) {}
  document.querySelectorAll('.ide-shell').forEach(el => {
    el.dataset.ideTheme = meta.id;
  });
  const sel = document.getElementById('ide-theme-select');
  if (sel && sel.value !== meta.id) sel.value = meta.id;
  const pill = document.getElementById('ide-st-theme');
  if (pill) {
    const labelSpan = pill.querySelector('span');
    if (labelSpan) labelSpan.textContent = meta.label;
    else pill.textContent = meta.label;
  }
  return meta;
}

function ideCycleTheme() {
  const cur = ideGetTheme();
  const idx = IDE_THEMES.findIndex(t => t.id === cur);
  const next = IDE_THEMES[(idx + 1) % IDE_THEMES.length];
  return ideSetTheme(next.id);
}

function ideLangLabel(lang) {
  return IDE_LANG_LABELS[lang] || 'Plain Text';
}

const IDE_SVG_PATHS = {
  files: '<path d="M20 7h-9l-2-2H4a2 2 0 0 0-2 2v10a2 2 0 0 0 2 2h16a2 2 0 0 0 2-2V9a2 2 0 0 0-2-2Z"/><path d="M2 10h20"/>',
  search: '<circle cx="11" cy="11" r="7"/><path d="m21 21-4.3-4.3"/>',
  git: '<circle cx="6" cy="6" r="2.5"/><circle cx="18" cy="18" r="2.5"/><circle cx="6" cy="18" r="2.5"/><path d="M6 8.5v7M8.5 6H13a3 3 0 0 1 3 3v6.5"/>',
  symbols: '<path d="m8 6-6 6 6 6M16 6l6 6-6 6"/>',
  history: '<path d="M3 12a9 9 0 1 0 3-6.7L3 8"/><path d="M3 3v5h5M12 7v5l3 2"/>',
  terminal: '<path d="m5 7 5 5-5 5M12 17h7"/>',
  menu: '<path d="M4 7h16M4 12h16M4 17h10"/>',
  home: '<path d="m3 10.5 9-7 9 7"/><path d="M5 9.5V20h5v-6h4v6h5V9.5"/>',
  'arrow-left': '<path d="m15 18-6-6 6-6"/><path d="M9 12h12"/>',
  'chevron-right': '<path d="m9 18 6-6-6-6"/>',
  'chevron-down': '<path d="m6 9 6 6 6-6"/>',
  plus: '<path d="M12 5v14M5 12h14"/>',
  'file-plus': '<path d="M14 2H6a2 2 0 0 0-2 2v16a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V8Z"/><path d="M14 2v6h6M12 11v6M9 14h6"/>',
  'folder-plus': '<path d="M20 7h-9l-2-2H4a2 2 0 0 0-2 2v10a2 2 0 0 0 2 2h16a2 2 0 0 0 2-2V9a2 2 0 0 0-2-2Z"/><path d="M12 11v5M9.5 13.5h5"/>',
  'folder-open': '<path d="M2 8a2 2 0 0 1 2-2h5l2 2h9a2 2 0 0 1 2 2v1H4l-2 7Z"/><path d="M4 11h18l-2 7a2 2 0 0 1-2 1.5H4Z"/>',
  pencil: '<path d="M12 20h9"/><path d="M16.5 3.5a2.1 2.1 0 0 1 3 3L7 19l-4 1 1-4Z"/>',
  trash: '<path d="M3 6h18M8 6V4h8v2M6 6l1 14h10l1-14"/>',
  refresh: '<path d="M20 11a8 8 0 1 0-2.3 5.7"/><path d="M20 4v7h-7"/>',
  command: '<path d="M18 3a3 3 0 0 0-3 3v12a3 3 0 1 0 3-3H6a3 3 0 1 0 3 3V6a3 3 0 1 0-3 3h12a3 3 0 0 0 0-6Z"/>',
  check: '<circle cx="12" cy="12" r="9"/><path d="m8.5 12.5 2.4 2.4 4.6-5.2"/>',
  sparkles: '<path d="m12 3 1.9 4.6L18.5 9.5l-4.6 1.9L12 16l-1.9-4.6L5.5 9.5l4.6-1.9Z"/>',
  save: '<path d="M19 21H5a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2h11l5 5v11a2 2 0 0 1-2 2Z"/><path d="M17 21v-8H7v8M7 3v5h8"/>',
  chat: '<path d="M21 15a2 2 0 0 1-2 2H8l-5 4V5a2 2 0 0 1 2-2h14a2 2 0 0 1 2 2Z"/>',
  maximize: '<path d="M15 3h6v6M9 21H3v-6M21 3l-7 7M3 21l7-7"/>',
  minimize: '<path d="M4 14h6v6M20 10h-6V4M14 10l7-7M10 14l-7 7"/>',
  palette: '<circle cx="13.5" cy="6.5" r="1"/><circle cx="17.5" cy="10.5" r="1"/><circle cx="8.5" cy="7.5" r="1"/><circle cx="6.5" cy="12.5" r="1"/><path d="M12 2a10 10 0 1 0 0 20 2 2 0 0 0 2-2v-.5a2 2 0 0 1 2-2h2a4 4 0 0 0 4-4C22 6.5 17.5 2 12 2Z"/>',
  alert: '<path d="M10.3 3.9 1.8 18a2 2 0 0 0 1.7 3h17a2 2 0 0 0 1.7-3L13.7 3.9a2 2 0 0 0-3.4 0Z"/><path d="M12 9v4M12 17h.01"/>',
  branch: '<path d="M6 3v12M18 9a3 3 0 1 0 0-6 3 3 0 0 0 0 6ZM6 21a3 3 0 1 0 0-6 3 3 0 0 0 0 6ZM18 9a9 9 0 0 1-9 9"/>',
  diff: '<path d="M12 3v14M5 10h14M5 21h14"/>',
  x: '<path d="M18 6 6 18M6 6l12 12"/>',
  folder: '<path d="M3 6a2 2 0 0 1 2-2h4l2 2h8a2 2 0 0 1 2 2v10a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2Z"/>',
  file: '<path d="M14 2H6a2 2 0 0 0-2 2v16a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V8Z"/><path d="M14 2v6h6"/>',
  'file-code': '<path d="M14 2H6a2 2 0 0 0-2 2v16a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V8Z"/><path d="M14 2v6h6M10 13l-2 2 2 2M14 13l2 2-2 2"/>',
  braces: '<path d="M8 3H7a2 2 0 0 0-2 2v5a2 2 0 0 1-2 2 2 2 0 0 1 2 2v5a2 2 0 0 0 2 2h1M16 3h1a2 2 0 0 1 2 2v5a2 2 0 0 0 2 2 2 2 0 0 0-2 2v5a2 2 0 0 1-2 2h-1"/>',
  play: '<path d="m6 4 14 8-14 8Z"/>',
  send: '<path d="m22 2-7 20-4-9-9-4Z"/><path d="M22 2 11 13"/>',
  globe: '<circle cx="12" cy="12" r="9"/><path d="M3 12h18M12 3a15 15 0 0 1 0 18M12 3a15 15 0 0 0 0 18"/>',
  external: '<path d="M14 4h6v6M20 4l-9 9M18 14v5a1 1 0 0 1-1 1H5a1 1 0 0 1-1-1V7a1 1 0 0 1 1-1h5"/>',
  minus: '<path d="M5 12h14"/>',
  undo: '<path d="M3 7v6h6"/><path d="M21 17a9 9 0 0 0-9-9 9 9 0 0 0-6 2.3L3 13"/>',
  download: '<path d="M12 3v12M7 10l5 5 5-5M5 21h14"/>',
  upload: '<path d="M12 15V3M7 8l5-5 5 5M5 21h14"/>'
};

function ideIcon(name, size) {
  const s = size || 15;
  const path = IDE_SVG_PATHS[name] || IDE_SVG_PATHS.file;
  return '<svg class="ide-svg" width="' + s + '" height="' + s + '" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.85" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">' + path + '</svg>';
}

function ideFileIcon(name, isDir) {
  if (isDir) return ideIcon('folder', 14);
  const ext = String(name || '').split('.').pop().toLowerCase();
  if (['json', 'toml', 'yaml', 'yml'].includes(ext)) return ideIcon('braces', 14);
  if (['rs', 'js', 'mjs', 'cjs', 'jsx', 'ts', 'tsx', 'py', 'go', 'swift', 'html', 'htm', 'css', 'sql'].includes(ext)) return ideIcon('file-code', 14);
  if (['sh', 'zsh'].includes(ext)) return ideIcon('terminal', 14);
  return ideIcon('file', 14);
}

function ideFileIconClass(name, isDir) {
  if (isDir) return 'dir';
  const ext = String(name || '').split('.').pop().toLowerCase();
  if (['rs', 'go', 'swift'].includes(ext)) return 'rs';
  if (['js', 'mjs', 'cjs', 'jsx', 'ts', 'tsx'].includes(ext)) return 'js';
  if (['html', 'htm', 'md'].includes(ext)) return 'html';
  if (['css'].includes(ext)) return 'css';
  if (['py'].includes(ext)) return 'py';
  if (['json', 'toml', 'yaml', 'yml'].includes(ext)) return 'cfg';
  return 'txt';
}

function ideCursorPos(ta) {
  if (!ta) return { line: 1, col: 1 };
  const before = String(ta.value || '').slice(0, ta.selectionStart || 0);
  const lines = before.split('\n');
  return { line: lines.length, col: lines[lines.length - 1].length + 1 };
}

function ideNormalizeText(raw) {
  return String(raw == null ? '' : raw).replace(/\r\n?/g, '\n');
}

const IDE_KEYWORDS = {
  rust: new Set([
    'fn', 'let', 'mut', 'const', 'static', 'pub', 'struct', 'enum', 'impl', 'trait',
    'match', 'if', 'else', 'for', 'while', 'loop', 'break', 'continue', 'return', 'use',
    'mod', 'async', 'await', 'where', 'ref', 'self', 'super', 'crate', 'move', 'in', 'as',
    'type', 'dyn', 'unsafe', 'extern', 'true', 'false'
  ]),
  javascript: new Set([
    'function', 'const', 'let', 'var', 'return', 'if', 'else', 'for', 'while', 'do',
    'switch', 'case', 'break', 'continue', 'class', 'extends', 'new', 'async', 'await',
    'import', 'export', 'from', 'default', 'try', 'catch', 'finally', 'throw', 'typeof',
    'instanceof', 'in', 'of', 'void', 'delete', 'true', 'false', 'null', 'undefined',
    'this', 'super', 'yield'
  ]),
  typescript: new Set([
    'function', 'const', 'let', 'var', 'return', 'if', 'else', 'for', 'while', 'do',
    'switch', 'case', 'break', 'continue', 'class', 'extends', 'implements', 'interface',
    'type', 'enum', 'namespace', 'new', 'async', 'await', 'import', 'export', 'from',
    'default', 'try', 'catch', 'finally', 'throw', 'typeof', 'instanceof', 'in', 'of',
    'as', 'is', 'keyof', 'void', 'delete', 'true', 'false', 'null', 'undefined', 'this',
    'super', 'public', 'private', 'protected', 'readonly', 'abstract', 'override', 'yield'
  ]),
  python: new Set([
    'def', 'class', 'return', 'if', 'elif', 'else', 'for', 'while', 'break', 'continue',
    'in', 'is', 'not', 'and', 'or', 'import', 'from', 'as', 'with', 'try', 'except',
    'finally', 'raise', 'pass', 'None', 'True', 'False', 'async', 'await', 'lambda',
    'yield', 'global', 'nonlocal', 'del', 'assert'
  ]),
  go: new Set([
    'func', 'var', 'const', 'type', 'struct', 'interface', 'package', 'import', 'return',
    'if', 'else', 'for', 'range', 'switch', 'case', 'default', 'break', 'continue', 'go',
    'defer', 'chan', 'map', 'select', 'fallthrough', 'true', 'false', 'nil'
  ]),
  swift: new Set([
    'func', 'let', 'var', 'struct', 'class', 'enum', 'protocol', 'extension', 'import',
    'return', 'if', 'else', 'guard', 'for', 'in', 'while', 'repeat', 'switch', 'case',
    'default', 'break', 'continue', 'async', 'await', 'try', 'catch', 'throw', 'throws',
    'rethrows', 'defer', 'where', 'as', 'is', 'true', 'false', 'nil', 'self', 'Self',
    'private', 'public', 'internal', 'fileprivate', 'static', 'mutating', 'override'
  ]),
  sql: new Set([
    'select', 'from', 'where', 'insert', 'into', 'values', 'update', 'set', 'delete',
    'create', 'table', 'drop', 'alter', 'index', 'view', 'join', 'left', 'right', 'inner',
    'outer', 'full', 'on', 'group', 'by', 'order', 'having', 'limit', 'offset', 'as',
    'and', 'or', 'not', 'in', 'is', 'null', 'true', 'false', 'distinct', 'union', 'all',
    'case', 'when', 'then', 'else', 'end', 'primary', 'key', 'foreign', 'references',
    'default', 'exists', 'like', 'between', 'asc', 'desc'
  ]),
  shell: new Set([
    'if', 'then', 'else', 'elif', 'fi', 'for', 'in', 'do', 'done', 'while', 'until',
    'case', 'esac', 'function', 'return', 'export', 'local', 'readonly', 'unset',
    'echo', 'printf', 'cd', 'exit', 'true', 'false', 'source', 'eval', 'exec', 'set'
  ]),
  json: new Set(['true', 'false', 'null']),
  toml: new Set(['true', 'false']),
  yaml: new Set(['true', 'false', 'null', 'yes', 'no'])
};

const IDE_TYPES = {
  rust: new Set([
    'String', 'Vec', 'Option', 'Result', 'Box', 'Arc', 'Rc', 'HashMap', 'BTreeMap',
    'HashSet', 'Path', 'PathBuf', 'Self', 'Some', 'None', 'Ok', 'Err',
    'bool', 'char', 'str', 'u8', 'u16', 'u32', 'u64', 'u128', 'usize',
    'i8', 'i16', 'i32', 'i64', 'i128', 'isize', 'f32', 'f64'
  ]),
  typescript: new Set([
    'string', 'number', 'boolean', 'bigint', 'symbol', 'unknown', 'never', 'any',
    'object', 'Array', 'Map', 'Set', 'Promise', 'Record', 'Partial', 'Required',
    'Readonly', 'Pick', 'Omit', 'Date', 'RegExp', 'Error', 'JSON', 'Math', 'Object',
    'String', 'Number', 'Boolean', 'console', 'window', 'document'
  ]),
  javascript: new Set([
    'Array', 'Map', 'Set', 'Promise', 'Date', 'RegExp', 'Error', 'JSON', 'Math',
    'Object', 'String', 'Number', 'Boolean', 'Symbol', 'BigInt', 'console', 'window',
    'document', 'globalThis', 'URL', 'Uint8Array'
  ]),
  python: new Set([
    'int', 'float', 'str', 'bool', 'bytes', 'list', 'dict', 'set', 'tuple', 'object',
    'type', 'Optional', 'List', 'Dict', 'Set', 'Tuple', 'Any', 'Union', 'Callable',
    'self', 'cls'
  ]),
  go: new Set([
    'string', 'bool', 'byte', 'rune', 'error', 'any', 'int', 'int8', 'int16', 'int32',
    'int64', 'uint', 'uint8', 'uint16', 'uint32', 'uint64', 'uintptr', 'float32', 'float64'
  ]),
  swift: new Set([
    'String', 'Int', 'Double', 'Float', 'Bool', 'Array', 'Dictionary', 'Set',
    'Optional', 'Any', 'AnyObject', 'Void', 'Data', 'URL', 'Error'
  ]),
  sql: new Set([
    'int', 'integer', 'bigint', 'smallint', 'text', 'varchar', 'char', 'boolean',
    'float', 'double', 'real', 'numeric', 'decimal', 'date', 'timestamp', 'json', 'jsonb', 'blob', 'uuid'
  ])
};

function ideHlSpan(cls, text) {
  return '<span class="hl-' + cls + '">' + escHtml(text) + '</span>';
}

function ideReadQuoted(src, start, quote, allowEscape) {
  let i = start + 1;
  while (i < src.length) {
    const ch = src[i];
    if (allowEscape && ch === '\\') {
      i += 2;
      continue;
    }
    if (ch === quote) return i + 1;
    if (ch === '\n' && quote !== '`') return i;
    i++;
  }
  return src.length;
}

function ideSkipWsIndex(src, i) {
  while (i < src.length && (src[i] === ' ' || src[i] === '\t')) i++;
  return i;
}

function ideHighlightHtml(src) {
  let out = '';
  let i = 0;
  const n = src.length;
  while (i < n) {
    if (src.startsWith('<!--', i)) {
      const end = src.indexOf('-->', i + 4);
      const to = end === -1 ? n : end + 3;
      out += ideHlSpan('cmt', src.slice(i, to));
      i = to;
      continue;
    }
    if (src[i] === '<') {
      const m = src.slice(i).match(/^<\/?([a-zA-Z][\w:-]*)/);
      if (m) {
        const bracketLen = src[i + 1] === '/' ? 2 : 1;
        out += ideHlSpan('op', src.slice(i, i + bracketLen));
        out += ideHlSpan('kw', m[1]);
        i += m[0].length;
        while (i < n && src[i] !== '>') {
          if (src[i] === '"' || src[i] === "'") {
            const to = ideReadQuoted(src, i, src[i], true);
            out += ideHlSpan('str', src.slice(i, to));
            i = to;
          } else if (src.startsWith('/>', i)) {
            out += ideHlSpan('op', '/>');
            i += 2;
            break;
          } else if (src[i] === '=') {
            out += ideHlSpan('op', '=');
            i++;
          } else if (/[a-zA-Z_@:]/.test(src[i])) {
            const am = src.slice(i).match(/^[a-zA-Z_@:][\w.:-]*/);
            out += ideHlSpan('prop', am[0]);
            i += am[0].length;
          } else {
            out += escHtml(src[i]);
            i++;
          }
        }
        if (i < n && src[i] === '>') {
          out += ideHlSpan('op', '>');
          i++;
        }
        continue;
      }
      if (src.startsWith('<!DOCTYPE', i) || src.startsWith('<!doctype', i)) {
        const end = src.indexOf('>', i);
        const to = end === -1 ? n : end + 1;
        out += ideHlSpan('type', src.slice(i, to));
        i = to;
        continue;
      }
    }
    const nextLt = src.indexOf('<', i + 1);
    const to = nextLt === -1 ? n : nextLt;
    out += escHtml(src.slice(i, to));
    i = to;
  }
  return out;
}

function ideHighlightCss(src) {
  let out = '';
  let i = 0;
  const n = src.length;
  let inBlock = 0;
  while (i < n) {
    if (src.startsWith('/*', i)) {
      const end = src.indexOf('*/', i + 2);
      const to = end === -1 ? n : end + 2;
      out += ideHlSpan('cmt', src.slice(i, to));
      i = to;
      continue;
    }
    if (src[i] === '"' || src[i] === "'") {
      const to = ideReadQuoted(src, i, src[i], true);
      out += ideHlSpan('str', src.slice(i, to));
      i = to;
      continue;
    }
    if (src[i] === '{') { inBlock++; out += ideHlSpan('op', '{'); i++; continue; }
    if (src[i] === '}') { inBlock = Math.max(0, inBlock - 1); out += ideHlSpan('op', '}'); i++; continue; }
    if (src[i] === '@' && /[a-zA-Z]/.test(src[i + 1] || '')) {
      const m = src.slice(i).match(/^@[a-zA-Z-]+/);
      out += ideHlSpan('kw', m[0]);
      i += m[0].length;
      continue;
    }
    if (src[i] === '#') {
      const hex = src.slice(i).match(/^#[0-9a-fA-F]{3,8}\b/);
      if (hex && inBlock > 0) {
        out += ideHlSpan('num', hex[0]);
        i += hex[0].length;
        continue;
      }
      const idSel = src.slice(i).match(/^#[\w-]+/);
      if (idSel) {
        out += ideHlSpan('type', idSel[0]);
        i += idSel[0].length;
        continue;
      }
    }
    if (inBlock === 0 && src[i] === '.' && /[a-zA-Z_-]/.test(src[i + 1] || '')) {
      const m = src.slice(i).match(/^\.[a-zA-Z_-][\w-]*/);
      out += ideHlSpan('fn', m[0]);
      i += m[0].length;
      continue;
    }
    if (inBlock > 0 && /[a-zA-Z-]/.test(src[i])) {
      const m = src.slice(i).match(/^[a-zA-Z-]+/);
      const after = ideSkipWsIndex(src, i + m[0].length);
      if (src[after] === ':') {
        out += ideHlSpan('prop', m[0]);
        i += m[0].length;
        continue;
      }
      if (src[after] === '(') {
        out += ideHlSpan('fn', m[0]);
        i += m[0].length;
        continue;
      }
      if (['important', 'none', 'auto', 'solid', 'flex', 'grid', 'block', 'inline', 'relative', 'absolute', 'fixed', 'sticky'].includes(m[0])) {
        out += ideHlSpan('kw', m[0]);
        i += m[0].length;
        continue;
      }
      out += escHtml(m[0]);
      i += m[0].length;
      continue;
    }
    const num = src.slice(i).match(/^\d+(?:\.\d+)?(?:px|em|rem|%|vh|vw|deg|s|ms|fr)?\b/);
    if (num) {
      out += ideHlSpan('num', num[0]);
      i += num[0].length;
      continue;
    }
    if (':;,>+~()[]'.includes(src[i])) {
      out += ideHlSpan('op', src[i]);
      i++;
      continue;
    }
    if (inBlock === 0 && /[a-zA-Z]/.test(src[i])) {
      const m = src.slice(i).match(/^[a-zA-Z][\w-]*/);
      out += ideHlSpan('kw', m[0]);
      i += m[0].length;
      continue;
    }
    out += escHtml(src[i]);
    i++;
  }
  return out;
}

function ideHighlightMarkdown(src) {
  const lines = src.split('\n');
  let inFence = false;
  return lines.map(line => {
    if (/^\s*```/.test(line)) {
      inFence = !inFence;
      return ideHlSpan('cmt', line);
    }
    if (inFence) return ideHlSpan('str', line);
    if (/^#{1,6}\s+/.test(line)) return ideHlSpan('kw', line);
    if (/^\s*>\s*/.test(line)) return ideHlSpan('cmt', line);
    let out = '';
    let i = 0;
    while (i < line.length) {
      if (line[i] === '`') {
        const end = line.indexOf('`', i + 1);
        const to = end === -1 ? line.length : end + 1;
        out += ideHlSpan('str', line.slice(i, to));
        i = to;
      } else if (line.startsWith('**', i)) {
        const end = line.indexOf('**', i + 2);
        if (end !== -1) {
          out += ideHlSpan('type', line.slice(i, end + 2));
          i = end + 2;
        } else {
          out += escHtml('**');
          i += 2;
        }
      } else if (/^\s*[-*+]\s/.test(line.slice(i)) && i === 0) {
        const m = line.match(/^\s*[-*+]\s/);
        out += ideHlSpan('op', m[0]);
        i = m[0].length;
      } else if (line[i] === '[') {
        const m = line.slice(i).match(/^\[([^\]]+)\]\(([^)]+)\)/);
        if (m) {
          out += ideHlSpan('fn', '[' + m[1] + ']') + ideHlSpan('prop', '(' + m[2] + ')');
          i += m[0].length;
          continue;
        }
        out += escHtml(line[i]);
        i++;
      } else {
        out += escHtml(line[i]);
        i++;
      }
    }
    return out;
  }).join('\n');
}

function ideHighlightGeneric(src, lang) {
  const kwSet = IDE_KEYWORDS[lang] || new Set();
  const typeSet = IDE_TYPES[lang] || new Set();
  const hashCmt = lang === 'python' || lang === 'shell' || lang === 'toml' || lang === 'yaml';
  const sqlCmt = lang === 'sql';
  const cCmt = !hashCmt && !sqlCmt && lang !== 'json';
  const isRust = lang === 'rust';
  const isPy = lang === 'python';
  const isJson = lang === 'json';
  const isToml = lang === 'toml';
  const isYaml = lang === 'yaml';
  const isSql = lang === 'sql';

  let out = '';
  let i = 0;
  const n = src.length;
  let prevNonWs = '';

  while (i < n) {
    const ch = src[i];
    const next = src[i + 1] || '';

    // Comments
    if (cCmt && ch === '/' && next === '/') {
      const end = src.indexOf('\n', i);
      const to = end === -1 ? n : end;
      out += ideHlSpan('cmt', src.slice(i, to));
      i = to;
      continue;
    }
    if (cCmt && ch === '/' && next === '*') {
      const end = src.indexOf('*/', i + 2);
      const to = end === -1 ? n : end + 2;
      out += ideHlSpan('cmt', src.slice(i, to));
      i = to;
      continue;
    }
    if (hashCmt && ch === '#' && !(isRust && next === '[')) {
      const end = src.indexOf('\n', i);
      const to = end === -1 ? n : end;
      out += ideHlSpan('cmt', src.slice(i, to));
      i = to;
      continue;
    }
    if (sqlCmt && ch === '-' && next === '-') {
      const end = src.indexOf('\n', i);
      const to = end === -1 ? n : end;
      out += ideHlSpan('cmt', src.slice(i, to));
      i = to;
      continue;
    }
    if (sqlCmt && ch === '/' && next === '*') {
      const end = src.indexOf('*/', i + 2);
      const to = end === -1 ? n : end + 2;
      out += ideHlSpan('cmt', src.slice(i, to));
      i = to;
      continue;
    }

    // Rust attributes #[derive(...)] and TOML section headers [package]
    if (isRust && ch === '#' && (next === '[' || (next === '!' && src[i + 2] === '['))) {
      const end = src.indexOf(']', i);
      const lineEnd = src.indexOf('\n', i);
      const to = end !== -1 && (lineEnd === -1 || end < lineEnd) ? end + 1 : (lineEnd === -1 ? n : lineEnd);
      out += ideHlSpan('prop', src.slice(i, to));
      i = to;
      prevNonWs = ']';
      continue;
    }
    if (isToml && ch === '[' && (i === 0 || src[i - 1] === '\n')) {
      const end = src.indexOf(']', i);
      const lineEnd = src.indexOf('\n', i);
      const to = end !== -1 && (lineEnd === -1 || end < lineEnd) ? end + 1 : (lineEnd === -1 ? n : lineEnd);
      out += ideHlSpan('type', src.slice(i, to));
      i = to;
      prevNonWs = ']';
      continue;
    }

    // Python triple-quoted strings
    if (isPy && (src.startsWith('"""', i) || src.startsWith("'''", i))) {
      const q = src.slice(i, i + 3);
      const end = src.indexOf(q, i + 3);
      const to = end === -1 ? n : end + 3;
      out += ideHlSpan('str', src.slice(i, to));
      i = to;
      prevNonWs = '"';
      continue;
    }

    // Rust raw strings r"..." / r#"..."#
    if (isRust && ch === 'r' && (next === '"' || next === '#')) {
      let hashes = 0;
      let j = i + 1;
      while (src[j] === '#') { hashes++; j++; }
      if (src[j] === '"') {
        const close = '"' + '#'.repeat(hashes);
        const end = src.indexOf(close, j + 1);
        const to = end === -1 ? n : end + close.length;
        out += ideHlSpan('str', src.slice(i, to));
        i = to;
        prevNonWs = '"';
        continue;
      }
    }

    // Quoted strings & JSON object keys
    if (ch === '"' || (ch === "'" && !(isRust && /[a-zA-Z_]/.test(next) && src[i + 2] !== "'")) || (ch === '`' && !isJson && !isYaml && !isToml)) {
      const to = ideReadQuoted(src, i, ch, !isToml || ch === '"');
      const slice = src.slice(i, to);
      const after = ideSkipWsIndex(src, to);
      if (isJson && ch === '"' && src[after] === ':') {
        out += ideHlSpan('prop', slice);
      } else {
        out += ideHlSpan('str', slice);
      }
      i = to;
      prevNonWs = ch;
      continue;
    }

    // Rust lifetimes 'a / 'static
    if (isRust && ch === "'" && /[a-zA-Z_]/.test(next)) {
      const m = src.slice(i).match(/^'[a-zA-Z_]\w*/);
      out += ideHlSpan('type', m[0]);
      i += m[0].length;
      prevNonWs = 'a';
      continue;
    }

    // Decorators / shell vars
    if (isPy && ch === '@' && /[a-zA-Z_]/.test(next)) {
      const m = src.slice(i).match(/^@[a-zA-Z_][\w.]*/);
      out += ideHlSpan('prop', m[0]);
      i += m[0].length;
      continue;
    }
    if (lang === 'shell' && ch === '$') {
      const m = src.slice(i).match(/^\$(?:\{[^}]+\}|[a-zA-Z_]\w*|[@*#?0-9-])/);
      if (m) {
        out += ideHlSpan('prop', m[0]);
        i += m[0].length;
        continue;
      }
    }

    // Numbers (hex, bin, oct, decimal, sci, Rust numeric suffixes)
    if (/[0-9]/.test(ch)) {
      const m = src.slice(i).match(/^(?:0[xX][0-9a-fA-F_]+|0[bB][01_]+|0[oO][0-7_]+|\d[\d_]*(?:\.\d[\d_]*)?(?:[eE][+-]?\d+)?(?:[iu](?:8|16|32|64|128|size)|f(?:32|64))?)/);
      if (m) {
        out += ideHlSpan('num', m[0]);
        i += m[0].length;
        prevNonWs = '0';
        continue;
      }
    }

    // Identifiers, keywords, types, functions, properties
    if (/[a-zA-Z_$]/.test(ch)) {
      const m = src.slice(i).match(/^[a-zA-Z_$][\w$-]*/);
      const word = isYaml || isToml ? m[0] : src.slice(i).match(/^[a-zA-Z_$]\w*/)[0];
      const nextIdx = i + word.length;
      const after = ideSkipWsIndex(src, nextIdx);
      const cmp = isSql ? word.toLowerCase() : word;

      if (kwSet.has(cmp)) {
        out += ideHlSpan('kw', word);
      } else if (isRust && src[nextIdx] === '!') {
        out += ideHlSpan('fn', word + '!');
        i = nextIdx + 1;
        prevNonWs = '!';
        continue;
      } else if (!isRust && src[after] === '(' && !typeSet.has(cmp)) {
        out += ideHlSpan('fn', word);
      } else if (typeSet.has(cmp)) {
        out += ideHlSpan('type', word);
      } else if ((isYaml || isToml) && (src[after] === ':' || (isToml && src[after] === '='))) {
        out += ideHlSpan('prop', word);
      } else if (src[after] === '(') {
        out += ideHlSpan('fn', word);
      } else if (!isJson && !isSql && src[after] === ':' && (prevNonWs === '{' || prevNonWs === ',' || prevNonWs === '\n' || i === 0)) {
        out += ideHlSpan('prop', word);
      } else if (prevNonWs === '.') {
        out += ideHlSpan('prop', word);
      } else if (/^[A-Z][a-zA-Z0-9_]*$/.test(word) && !/^[A-Z0-9_]{2,}$/.test(word) && !isSql) {
        out += ideHlSpan('type', word);
      } else if (/^[A-Z][A-Z0-9_]{2,}$/.test(word) && !isSql) {
        out += ideHlSpan('num', word);
      } else {
        out += escHtml(word);
      }
      i = nextIdx;
      prevNonWs = word[word.length - 1];
      continue;
    }

    // Operators
    const opMatch = src.slice(i).match(/^(?:===|!==|=>|->|::|\.\.\.?|&&|\|\||==|!=|<=|>=|<<|>>|\+=|-=|\*=|\/=|&&=|\|\|=|\?\?|[+\-*/%=!<>&|^~?:])/);
    if (opMatch) {
      out += ideHlSpan('op', opMatch[0]);
      i += opMatch[0].length;
      prevNonWs = opMatch[0][opMatch[0].length - 1];
      continue;
    }

    if (ch === '\n') prevNonWs = '\n';
    else if (ch !== ' ' && ch !== '\t') prevNonWs = ch;
    out += escHtml(ch);
    i++;
  }
  return out;
}

function ideHighlightCode(raw, lang) {
  const src = ideNormalizeText(raw);
  if (!src) return '\n';
  const suffix = src.endsWith('\n') ? ' ' : '';
  if (lang === 'text') return escHtml(src) + suffix;
  if (lang === 'html') return ideHighlightHtml(src) + suffix;
  if (lang === 'css') return ideHighlightCss(src) + suffix;
  if (lang === 'markdown') return ideHighlightMarkdown(src) + suffix;
  return ideHighlightGeneric(src, lang) + suffix;
}
