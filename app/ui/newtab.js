const THEME_KEY = 'mochiagent.theme';
const LOCALE_KEY = 'mochiagent.locale';

const SHORTCUTS = {
  '@g': 'https://www.google.com/search?q={}',
  '!g': 'https://www.google.com/search?q={}',
  '@ddg': 'https://duckduckgo.com/?q={}',
  '!ddg': 'https://duckduckgo.com/?q={}',
  '@yt': 'https://www.youtube.com/results?search_query={}',
  '!yt': 'https://www.youtube.com/results?search_query={}',
  '@gh': 'https://github.com/search?q={}',
  '!gh': 'https://github.com/search?q={}',
  '@w': 'https://en.wikipedia.org/wiki/Special:Search?search={}',
  '!w': 'https://en.wikipedia.org/wiki/Special:Search?search={}',
  '@so': 'https://stackoverflow.com/search?q={}',
  '!so': 'https://stackoverflow.com/search?q={}',
  '@r': 'https://www.reddit.com/search/?q={}',
  '!r': 'https://www.reddit.com/search/?q={}',
  '@cr': 'https://crates.io/search?q={}',
  '@npm': 'https://www.npmjs.com/search?q={}',
  '@mdn': 'https://developer.mozilla.org/en-US/search?q={}'
};

const QUICK_SITES = [
  { title: 'Google', host: 'google.com', url: 'https://www.google.com', badge: 'G', bg: '#2563eb' },
  { title: 'GitHub', host: 'github.com', url: 'https://github.com', badge: 'GH', bg: '#1f2937' },
  { title: 'YouTube', host: 'youtube.com', url: 'https://www.youtube.com', badge: 'YT', bg: '#dc2626' },
  { title: 'DuckDuckGo', host: 'duckduckgo.com', url: 'https://duckduckgo.com', badge: 'D', bg: '#ea580c' },
  { title: 'Wikipedia', host: 'wikipedia.org', url: 'https://en.wikipedia.org', badge: 'W', bg: '#475569' },
  { title: 'Reddit', host: 'reddit.com', url: 'https://www.reddit.com', badge: 'R', bg: '#f97316' },
  { title: 'MDN Docs', host: 'developer.mozilla.org', url: 'https://developer.mozilla.org', badge: 'M', bg: '#0f172a' },
  { title: 'Stack Overflow', host: 'stackoverflow.com', url: 'https://stackoverflow.com', badge: 'SO', bg: '#ca8a04' }
];

const COPY = {
  en: { placeholder: 'Search the web or enter a URL…', go: 'Go', quick: 'Quick Access', hint: 'Type a URL above, pick a quick link, or ask MochiAgent on the right to browse or preview web pages here.', dir: 'ltr' },
  id: { placeholder: 'Cari di web atau ketik URL…', go: 'Buka', quick: 'Akses Cepat', hint: 'Ketik URL di atas, klik tautan cepat, atau minta MochiAgent di kanan untuk membuka atau menampilkan halaman web di sini.', dir: 'ltr' },
  zh: { placeholder: '搜索网页或输入网址…', go: '前往', quick: '快速访问', hint: '在上方输入网址、点击快捷链接，或在右侧让 MochiAgent 在此浏览或预览网页。', dir: 'ltr' },
  ja: { placeholder: 'Web を検索または URL を入力…', go: '開く', quick: 'クイックアクセス', hint: '上の欄に URL を入力するか、右側の MochiAgent に Web ページの閲覧やプレビューを依頼できます。', dir: 'ltr' },
  ko: { placeholder: '웹 검색 또는 URL 입력…', go: '이동', quick: '빠른 실행', hint: '위 입력창에 URL을 입력하거나 오른쪽 MochiAgent에 웹 탐색·미리보기를 요청하세요.', dir: 'ltr' },
  es: { placeholder: 'Busca en la web o escribe una URL…', go: 'Ir', quick: 'Acceso rápido', hint: 'Escribe una URL arriba, elige un enlace rápido o pide a MochiAgent a la derecha que abra páginas aquí.', dir: 'ltr' },
  fr: { placeholder: 'Rechercher sur le web ou saisir une URL…', go: 'Aller', quick: 'Accès rapide', hint: 'Saisissez une URL ci-dessus ou demandez à MochiAgent à droite d’ouvrir des pages ici.', dir: 'ltr' },
  de: { placeholder: 'Im Web suchen oder URL eingeben…', go: 'Los', quick: 'Schnellzugriff', hint: 'Gib oben eine URL ein oder bitte MochiAgent rechts, Seiten hier zu öffnen.', dir: 'ltr' },
  pt: { placeholder: 'Pesquise na web ou digite uma URL…', go: 'Ir', quick: 'Acesso rápido', hint: 'Digite uma URL acima ou peça ao MochiAgent à direita para abrir páginas aqui.', dir: 'ltr' },
  ar: { placeholder: 'ابحث في الويب أو أدخل رابطًا…', go: 'انتقال', quick: 'وصول سريع', hint: 'اكتب رابطًا أعلاه أو اطلب من MochiAgent على اليمين فتح الصفحات هنا.', dir: 'rtl' }
};

function normalizeInput(raw) {
  const q = String(raw || '').trim();
  if (!q) return null;
  const parts = q.split(/\s+/);
  if (parts.length >= 2) {
    const tpl = SHORTCUTS[parts[0].toLowerCase()];
    if (tpl) return tpl.replace('{}', encodeURIComponent(parts.slice(1).join(' ')));
  }
  if (/^https?:\/\//i.test(q)) return q;
  if (/^(localhost|127\.0\.0\.1|\[::1\])(:\d+)?([/?#]|$)/i.test(q)) return 'http://' + q;
  if (!/\s/.test(q) && /^[^./\s][^/\s]*\.[a-z]{2,}([/?#]|$)/i.test(q)) return 'https://' + q;
  return 'https://duckduckgo.com/?q=' + encodeURIComponent(q);
}

function applyTheme() {
  try {
    const theme = localStorage.getItem(THEME_KEY) || 'system';
    if (theme === 'system') delete document.documentElement.dataset.theme;
    else document.documentElement.dataset.theme = theme;
  } catch { void 0; }
}

function applyLocale() {
  let code = 'en';
  try { code = String(localStorage.getItem(LOCALE_KEY) || 'en').split(/[-_.]/)[0].toLowerCase(); } catch { void 0; }
  const c = COPY[code] || COPY.en;
  document.documentElement.lang = COPY[code] ? code : 'en';
  document.documentElement.dir = c.dir;
  document.getElementById('ntp-input').placeholder = c.placeholder;
  document.getElementById('ntp-go').textContent = c.go;
  document.getElementById('ntp-quick-title').textContent = c.quick;
  document.getElementById('ntp-hint').textContent = c.hint;
}

function updateClock() {
  const now = new Date();
  const hh = String(now.getHours()).padStart(2, '0');
  const mm = String(now.getMinutes()).padStart(2, '0');
  const el = document.getElementById('ntp-clock');
  if (el) el.textContent = hh + ':' + mm;
}

function renderShortcuts() {
  const host = document.getElementById('ntp-shortcuts');
  const chips = ['@g Google', '@yt YouTube', '@gh GitHub', '@w Wiki', '@so Stack', '@cr Crates', '@npm npm', '@mdn MDN'];
  host.replaceChildren(...chips.map(label => {
    const prefix = label.split(' ')[0];
    const btn = document.createElement('button');
    btn.type = 'button';
    btn.className = 'ntp-pill';
    btn.textContent = label;
    btn.onclick = () => {
      const inp = document.getElementById('ntp-input');
      inp.value = prefix + ' ';
      inp.focus();
    };
    return btn;
  }));
}

function renderGrid() {
  const grid = document.getElementById('ntp-grid');
  grid.replaceChildren(...QUICK_SITES.map(site => {
    const a = document.createElement('a');
    a.className = 'ntp-tile';
    a.href = site.url;
    const ico = document.createElement('span');
    ico.className = 'ntp-ico';
    ico.style.background = site.bg;
    ico.textContent = site.badge;
    const meta = document.createElement('span');
    meta.className = 'ntp-tile-meta';
    const b = document.createElement('b');
    b.textContent = site.title;
    const small = document.createElement('small');
    small.textContent = site.host;
    meta.append(b, small);
    a.append(ico, meta);
    return a;
  }));
}

document.getElementById('ntp-form').addEventListener('submit', (event) => {
  event.preventDefault();
  const target = normalizeInput(document.getElementById('ntp-input').value);
  if (target) window.location.href = target;
});

applyTheme();
applyLocale();
updateClock();
setInterval(updateClock, 15000);
renderShortcuts();
renderGrid();
