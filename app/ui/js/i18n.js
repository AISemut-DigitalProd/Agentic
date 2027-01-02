const I18N_KEY = 'mochiagent.locale';
const I18N_DEFAULT = 'en';

const I18N_LOCALES = [
  { code: 'en', label: 'English', englishName: 'English', badge: 'EN', dir: 'ltr' },
  { code: 'id', label: 'Bahasa Indonesia', englishName: 'Indonesian', badge: 'ID', dir: 'ltr' },
  { code: 'zh', label: '中文 (简体)', englishName: 'Chinese', badge: '中', dir: 'ltr' },
  { code: 'ja', label: '日本語', englishName: 'Japanese', badge: '日', dir: 'ltr' },
  { code: 'ko', label: '한국어', englishName: 'Korean', badge: '한', dir: 'ltr' },
  { code: 'es', label: 'Español', englishName: 'Spanish', badge: 'ES', dir: 'ltr' },
  { code: 'fr', label: 'Français', englishName: 'French', badge: 'FR', dir: 'ltr' },
  { code: 'de', label: 'Deutsch', englishName: 'German', badge: 'DE', dir: 'ltr' },
  { code: 'pt', label: 'Português', englishName: 'Portuguese', badge: 'PT', dir: 'ltr' },
  { code: 'ar', label: 'العربية', englishName: 'Arabic', badge: 'ع', dir: 'rtl' }
];

const I18N_DICT = {
  en: {
    'group.chat': 'Chat',
    'group.projects': 'Projects',
    'group.motion': 'Motion',
    'group.automation': 'Automation',
    'group.knowledge': 'Library',
    'group.safety': 'Safety',
    'group.system': 'System',
    'nav.mainNav': 'Main navigation',
    'nav.menu': 'Menu',
    'nav.closeMenu': 'Close menu',
    'nav.toggleTheme': 'Toggle theme',
    'nav.switchTheme': 'Switch theme ({theme})',
    'chat.new': 'New chat',
    'chat.search': 'Search chats',
    'chat.saveSkill': 'Save as skill',
    'chat.saveSkillTitle': 'Save this session as a skill',
    'chat.sessionTokens': 'Session tokens',
    'chat.tokIn': 'In',
    'chat.tokOut': 'Out',
    'chat.tokCache': 'Cache',
    'chat.tokTotal': 'Total',
    'chat.noHistory': 'No history yet',
    'chat.noMatch': 'No matching chats',
    'chat.untitled': 'Untitled',
    'chat.ariaLog': 'Conversation with agent',
    'topbar.selectModel': 'Select model',
    'topbar.estop': 'E-Stop',
    'topbar.estopTitle': 'Stop all agent activity now',
    'topbar.estopAria': 'Emergency stop',
    'topbar.ready': 'Ready',
    'topbar.side': 'Side',
    'topbar.split': 'Split',
    'topbar.splitTitle': 'Split view',
    'topbar.fullTab': 'Full Tab',
    'topbar.layoutTitle': 'Change panel layout',
    'topbar.live': 'Live',
    'topbar.milestones': 'Milestones',
    'empty.title': 'How can I help?',
    'empty.sub': 'Ask a question or give a task. MochiAgent browses the web, reads, clicks, and reports back clearly.',
    'chip.1': 'Summarize this page',
    'chip.2': 'Search info on the web',
    'chip.3': 'Fill the form in this tab',
    'chip.4': 'Organize files in a folder',
    'setup.title': 'Set up a model first',
    'setup.desc': 'Enter your provider, model, and API key in Settings.',
    'setup.open': 'Open Settings',
    'composer.placeholder': 'Ask MochiAgent, or tell it to get something done',
    'composer.attach': 'Attach image',
    'composer.mention': 'Mention tab (@)',
    'composer.voice': 'Hold to speak',
    'composer.pause': 'Pause',
    'composer.resume': 'Resume',
    'composer.pauseTitle': 'Pause / Resume',
    'composer.stop': 'Stop',
    'composer.stopTitle': 'Stop agent',
    'composer.send': 'Send',
    'composer.hint': 'AI can make mistakes. Check important info.',
    'approval.deny': 'Deny',
    'approval.allowOnce': 'Allow once',
    'approval.alwaysAllow': 'Always allow',
    'approval.detailsAria': 'Action details',
    'estop.banner': 'Emergency stop is active. Schedules, gateway, and background jobs are paused until you turn it off. Commands you type still run.',
    'estop.release': 'Release E-Stop',
    'output.resize': 'Drag to resize',
    'output.reload': 'Reload',
    'output.openTab': 'Open in new tab',
    'output.close': 'Close',
    'kit.continue': 'Continue',
    'kit.cancel': 'Cancel',
    'tabs.newTab': 'New tab',
    'tabs.closeTab': 'Close tab',
    'page.settings.title': 'Settings',
    'page.settings.desc': 'Theme, language, AI models, token compression, embeddings, and safety.',
    'page.doctor.title': 'System health',
    'page.llm.title': 'AI models',
    'page.mcp.title': 'MCP servers',
    'page.cliAgents.title': 'CLI Agents',
    'page.browser_engine.title': 'Browser Engine',
    'page.profiles.title': 'Profiles',
    'page.gateway.title': 'Telegram',
    'page.export.title': 'Export sessions',
    'page.skills.title': 'Skills',
    'page.memory.title': 'Memory',
    'page.memsearch.title': 'Search memory',
    'page.history.title': 'History',
    'page.usage.title': 'Token usage',
    'page.userprofile.title': 'User profile',
    'page.sitenotes.title': 'Site notes',
    'page.obsidian.title': 'Obsidian Hub',
    'page.marketplace.title': 'Marketplace',
    'page.self_improve.title': 'Self-Improve',
    'page.hotbm.title': 'Bookmarks',
    'page.goals.title': 'Goals',
    'page.schedules.title': 'Schedules',
    'page.watch.title': 'Watch pages',
    'page.runs.title': 'Run history',
    'page.replay.title': 'Replay',
    'page.ide.title': 'IDE Studio',
    'page.orchestrate.title': 'Orchestrator',
    'page.swe.title': 'Engineering Queue',
    'page.hermes_hub.title': 'Bot & Gateway Hub',
    'page.permissions.title': 'Approvals',
    'page.accounts.title': 'Signed-in accounts',
    'page.egress.title': 'Egress',
    'page.parental.title': 'Parental mode',
    'page.rollback.title': 'Rollback',
    'page.vpn.title': 'VPN & Shield',
    'settings.tab.models': 'Models',
    'settings.tab.appearance': 'Appearance',
    'settings.tab.agent': 'Agent',
    'settings.tab.safety': 'Safety',
    'settings.tab.extra': 'Embeddings & Voice',
    'settings.card.models.title': 'Models & routing',
    'settings.card.models.desc': 'Load models from your provider, select multiple active models, set thinking effort, and enable round-robin.',
    'settings.card.appearance.title': 'Appearance',
    'settings.card.appearance.desc': 'Customize how MochiAgent looks.',
    'settings.card.language.title': 'Language',
    'settings.card.language.desc': 'Choose the display language for the interface and backend agent messages. Changes apply immediately.',
    'settings.card.agent.title': 'Agent & tokens',
    'settings.card.agent.desc': 'Token compression, sandbox isolation, and agent execution.',
    'settings.card.safety.title': 'Safety',
    'settings.card.safety.desc': 'Protection layers before the agent takes action.',
    'settings.card.embed.title': 'Embeddings',
    'settings.card.embed.desc': 'Used for semantic memory search.',
    'settings.card.voice.title': 'Voice',
    'settings.card.voice.desc': 'Speech-to-text input and spoken action narration.',
    'settings.theme.label': 'Theme',
    'settings.theme.hint': 'Choose the UI appearance for MochiAgent.',
    'settings.theme.system': 'System',
    'settings.theme.dark': 'Dark',
    'settings.theme.light': 'Light',
    'settings.theme.gundam': 'Gundam (RX-78-2)',
    'settings.theme.midnight': 'Midnight Indigo',
    'settings.theme.nord': 'Nord Frost',
    'settings.theme.sakura': 'Sakura Kyoto',
    'settings.theme.emerald': 'Emerald Brass',
    'settings.lang.label': 'Interface & agent language',
    'settings.lang.hint': 'Updates navigation, settings, controls, and agent status messages.',
    'settings.lang.rtlBadge': 'RTL',
    'settings.lang.applied': 'Language updated to {lang}.',
    'settings.sandbox.label': 'Python sandbox mode',
    'settings.sandbox.hint': 'How isolated agent-run Python code should be.',
    'settings.field.label': 'Model name',
    'settings.field.label.hint': 'Name shown in the model picker.',
    'settings.field.baseUrl': 'Model URL',
    'settings.field.baseUrl.hint': 'OpenAI-compatible API endpoint.',
    'settings.field.model': 'Model ID',
    'settings.field.model.hint': 'Example: gpt-4o or a model ID on your server.',
    'settings.field.apiKey': 'API key',
    'settings.field.apiKey.hint': 'Stored securely and never shown again.',
    'settings.field.embedBase': 'Embeddings URL',
    'settings.field.embedModel': 'Embeddings model',
    'settings.field.embedApiKey': 'Embeddings API key',
    'settings.field.whisperModel': 'Whisper model',
    'settings.field.whisperModel.hint': 'Path to a whisper.cpp ggml model file for speech-to-text. AGENTIC_WHISPER_MODEL overrides this.',
    'settings.toggle.contextCompress': 'Compress context tokens',
    'settings.toggle.contextCompress.hint': 'Compact bulky tool outputs and summarize long history to save tokens while preserving prompt cache prefixes.',
    'settings.toggle.mixtureEnabled': 'Mixture of Agents',
    'settings.toggle.mixtureEnabled.hint': 'Multiple models answer together and merge results. More thorough, higher cost.',
    'settings.toggle.autoAllow': 'Auto-allow without asking',
    'settings.toggle.autoAllow.hint': 'Let the agent act without prompting for approval. Use with care.',
    'settings.toggle.smartApproval': 'Smart approval',
    'settings.toggle.smartApproval.hint': 'AI helps assess risky actions before asking you.',
    'settings.toggle.mcpOsvCheck': 'Scan MCP servers for malware',
    'settings.toggle.mcpOsvCheck.hint': 'Check MCP server packages against vulnerability databases.',
    'settings.toggle.memoryWriteApproval': 'Approve memory writes',
    'settings.toggle.memoryWriteApproval.hint': 'New memories wait for your approval.',
    'settings.toggle.skillWriteApproval': 'Approve skill writes',
    'settings.toggle.skillWriteApproval.hint': 'New skills wait for your approval.',
    'settings.toggle.voiceNarration': 'Voice narration',
    'settings.toggle.voiceNarration.hint': 'Announce agent actions aloud. Applies immediately without reloading the model.',
    'settings.placeholder.saved': 'saved — type to replace',
    'settings.placeholder.notSet': 'not set',
    'settings.warning.plaintext': 'System keyring is unavailable, so API keys are stored as plaintext in the app data folder (readable only by your account). Unlock your system keyring and save again to move keys there.',
    'settings.action.save': 'Save',
    'settings.action.test': 'Test connection',
    'settings.provider.label': 'Provider',
    'settings.provider.hostedHint': 'Pick a provider to auto-fill the model URL, then enter the model ID and API key.',
    'settings.provider.localHint': 'Local server on your computer. An API key is usually not required.',
    'settings.provider.customHint': 'Enter your own OpenAI-compatible API URL.'
  },
  id: {
    'group.chat': 'Obrolan',
    'group.projects': 'Proyek',
    'group.motion': 'Motion',
    'group.automation': 'Otomasi',
    'group.knowledge': 'Pustaka',
    'group.safety': 'Keamanan',
    'group.system': 'Sistem',
    'nav.mainNav': 'Navigasi utama',
    'nav.menu': 'Menu',
    'nav.closeMenu': 'Tutup menu',
    'nav.toggleTheme': 'Ganti tema',
    'nav.switchTheme': 'Ganti tema ({theme})',
    'chat.new': 'Obrolan baru',
    'chat.search': 'Cari obrolan',
    'chat.saveSkill': 'Simpan sebagai skill',
    'chat.saveSkillTitle': 'Simpan sesi ini sebagai skill',
    'chat.sessionTokens': 'Token sesi',
    'chat.tokIn': 'Masuk',
    'chat.tokOut': 'Keluar',
    'chat.tokCache': 'Cache',
    'chat.tokTotal': 'Total',
    'chat.noHistory': 'Belum ada riwayat',
    'chat.noMatch': 'Tidak ada obrolan yang cocok',
    'chat.untitled': 'Tanpa judul',
    'chat.ariaLog': 'Percakapan dengan agen',
    'topbar.selectModel': 'Pilih model',
    'topbar.estop': 'E-Stop',
    'topbar.estopTitle': 'Hentikan semua aktivitas agen sekarang',
    'topbar.estopAria': 'Henti darurat',
    'topbar.ready': 'Siap',
    'topbar.side': 'Samping',
    'topbar.split': 'Bagi',
    'topbar.splitTitle': 'Tampilan terpisah',
    'topbar.fullTab': 'Tab Penuh',
    'topbar.layoutTitle': 'Ubah tata letak panel',
    'topbar.live': 'Langsung',
    'topbar.milestones': 'Tahapan',
    'empty.title': 'Ada yang bisa dibantu?',
    'empty.sub': 'Ajukan pertanyaan atau berikan tugas. MochiAgent menjelajah web, membaca, mengklik, dan melapor dengan jelas.',
    'chip.1': 'Ringkas halaman ini',
    'chip.2': 'Cari informasi di web',
    'chip.3': 'Isi formulir di tab ini',
    'chip.4': 'Rapikan berkas dalam folder',
    'setup.title': 'Atur model terlebih dahulu',
    'setup.desc': 'Masukkan penyedia, model, dan kunci API di Pengaturan.',
    'setup.open': 'Buka Pengaturan',
    'composer.placeholder': 'Tanya MochiAgent, atau minta kerjakan sesuatu',
    'composer.attach': 'Lampirkan gambar',
    'composer.mention': 'Sebut tab (@)',
    'composer.voice': 'Tahan untuk bicara',
    'composer.pause': 'Jeda',
    'composer.resume': 'Lanjutkan',
    'composer.pauseTitle': 'Jeda / Lanjutkan',
    'composer.stop': 'Hentikan',
    'composer.stopTitle': 'Hentikan agen',
    'composer.send': 'Kirim',
    'composer.hint': 'AI dapat membuat kesalahan. Periksa informasi penting.',
    'approval.deny': 'Tolak',
    'approval.allowOnce': 'Izinkan sekali',
    'approval.alwaysAllow': 'Selalu izinkan',
    'approval.detailsAria': 'Detail tindakan',
    'estop.banner': 'Henti darurat aktif. Jadwal, gateway, dan tugas latar dijeda hingga dimatikan. Perintah yang Anda ketik tetap berjalan.',
    'estop.release': 'Lepas E-Stop',
    'output.resize': 'Seret untuk ubah ukuran',
    'output.reload': 'Muat ulang',
    'output.openTab': 'Buka di tab baru',
    'output.close': 'Tutup',
    'kit.continue': 'Lanjutkan',
    'kit.cancel': 'Batal',
    'tabs.newTab': 'Tab baru',
    'tabs.closeTab': 'Tutup tab',
    'page.settings.title': 'Pengaturan',
    'page.settings.desc': 'Tema, bahasa, model AI, kompresi token, embeddings, dan keamanan.',
    'page.doctor.title': 'Kesehatan sistem',
    'page.llm.title': 'Model AI',
    'page.mcp.title': 'Server MCP',
    'page.cliAgents.title': 'Agen CLI',
    'page.browser_engine.title': 'Mesin Browser',
    'page.profiles.title': 'Profil',
    'page.gateway.title': 'Telegram',
    'page.export.title': 'Ekspor sesi',
    'page.skills.title': 'Skill',
    'page.memory.title': 'Memori',
    'page.memsearch.title': 'Cari memori',
    'page.history.title': 'Riwayat',
    'page.usage.title': 'Pemakaian token',
    'page.userprofile.title': 'Profil pengguna',
    'page.sitenotes.title': 'Catatan situs',
    'page.obsidian.title': 'Obsidian Hub',
    'page.marketplace.title': 'Marketplace',
    'page.self_improve.title': 'Peningkatan Diri',
    'page.hotbm.title': 'Bookmark',
    'page.goals.title': 'Target',
    'page.schedules.title': 'Jadwal',
    'page.watch.title': 'Pantau halaman',
    'page.runs.title': 'Riwayat jalan',
    'page.replay.title': 'Putar ulang',
    'page.ide.title': 'IDE Studio',
    'page.orchestrate.title': 'Orkestrator',
    'page.swe.title': 'Antrean Rekayasa',
    'page.hermes_hub.title': 'Hub Bot & Gateway',
    'page.permissions.title': 'Persetujuan',
    'page.accounts.title': 'Akun masuk',
    'page.egress.title': 'Egress',
    'page.parental.title': 'Mode orang tua',
    'page.rollback.title': 'Rollback',
    'page.vpn.title': 'VPN & Perisai',
    'settings.tab.models': 'Model',
    'settings.tab.appearance': 'Tampilan',
    'settings.tab.agent': 'Agen',
    'settings.tab.safety': 'Keamanan',
    'settings.tab.extra': 'Embeddings & Suara',
    'settings.card.models.title': 'Model & perutean',
    'settings.card.models.desc': 'Muat model dari penyedia, pilih beberapa model aktif, atur tingkat berpikir, dan aktifkan round-robin.',
    'settings.card.appearance.title': 'Tampilan',
    'settings.card.appearance.desc': 'Sesuaikan tampilan MochiAgent.',
    'settings.card.language.title': 'Bahasa',
    'settings.card.language.desc': 'Pilih bahasa antarmuka dan pesan status agen. Perubahan langsung diterapkan.',
    'settings.card.agent.title': 'Agen & token',
    'settings.card.agent.desc': 'Kompresi token, isolasi sandbox, dan eksekusi agen.',
    'settings.card.safety.title': 'Keamanan',
    'settings.card.safety.desc': 'Lapisan perlindungan sebelum agen mengambil tindakan.',
    'settings.card.embed.title': 'Embeddings',
    'settings.card.embed.desc': 'Digunakan untuk pencarian memori semantik.',
    'settings.card.voice.title': 'Suara',
    'settings.card.voice.desc': 'Input suara ke teks dan narasi tindakan lisan.',
    'settings.theme.label': 'Tema',
    'settings.theme.hint': 'Pilih tampilan UI untuk MochiAgent.',
    'settings.theme.system': 'Sistem',
    'settings.theme.dark': 'Gelap',
    'settings.theme.light': 'Terang',
    'settings.theme.gundam': 'Gundam (RX-78-2)',
    'settings.theme.midnight': 'Midnight Indigo',
    'settings.theme.nord': 'Nord Frost',
    'settings.theme.sakura': 'Sakura Kyoto',
    'settings.theme.emerald': 'Emerald Brass',
    'settings.lang.label': 'Bahasa antarmuka & agen',
    'settings.lang.hint': 'Memperbarui navigasi, pengaturan, kontrol, dan pesan status agen.',
    'settings.lang.rtlBadge': 'RTL',
    'settings.lang.applied': 'Bahasa diperbarui ke {lang}.',
    'settings.sandbox.label': 'Mode sandbox Python',
    'settings.sandbox.hint': 'Seberapa terisolasi kode Python yang dijalankan agen.',
    'settings.field.label': 'Nama model',
    'settings.field.label.hint': 'Nama yang ditampilkan di pemilih model.',
    'settings.field.baseUrl': 'URL model',
    'settings.field.baseUrl.hint': 'Endpoint API yang kompatibel dengan OpenAI.',
    'settings.field.model': 'ID model',
    'settings.field.model.hint': 'Contoh: gpt-4o atau ID model di server Anda.',
    'settings.field.apiKey': 'Kunci API',
    'settings.field.apiKey.hint': 'Disimpan dengan aman dan tidak ditampilkan lagi.',
    'settings.field.embedBase': 'URL Embeddings',
    'settings.field.embedModel': 'Model Embeddings',
    'settings.field.embedApiKey': 'Kunci API Embeddings',
    'settings.field.whisperModel': 'Model Whisper',
    'settings.field.whisperModel.hint': 'Path ke berkas model ggml whisper.cpp untuk transkripsi suara. AGENTIC_WHISPER_MODEL menimpa ini.',
    'settings.toggle.contextCompress': 'Kompres token konteks',
    'settings.toggle.contextCompress.hint': 'Padatkan keluaran alat besar dan ringkas riwayat panjang untuk menghemat token dengan menjaga prefix cache.',
    'settings.toggle.mixtureEnabled': 'Campuran Agen (Mixture of Agents)',
    'settings.toggle.mixtureEnabled.hint': 'Beberapa model menjawab bersama dan menggabungkan hasil. Lebih teliti, biaya lebih tinggi.',
    'settings.toggle.autoAllow': 'Izinkan otomatis tanpa bertanya',
    'settings.toggle.autoAllow.hint': 'Biarkan agen bertindak tanpa meminta persetujuan. Gunakan dengan hati-hati.',
    'settings.toggle.smartApproval': 'Persetujuan pintar',
    'settings.toggle.smartApproval.hint': 'AI membantu menilai tindakan berisiko sebelum bertanya kepada Anda.',
    'settings.toggle.mcpOsvCheck': 'Pindai server MCP dari malware',
    'settings.toggle.mcpOsvCheck.hint': 'Periksa paket server MCP terhadap basis data kerentanan.',
    'settings.toggle.memoryWriteApproval': 'Setujui penulisan memori',
    'settings.toggle.memoryWriteApproval.hint': 'Memori baru menunggu persetujuan Anda.',
    'settings.toggle.skillWriteApproval': 'Setujui penulisan skill',
    'settings.toggle.skillWriteApproval.hint': 'Skill baru menunggu persetujuan Anda.',
    'settings.toggle.voiceNarration': 'Narasi suara',
    'settings.toggle.voiceNarration.hint': 'Ucapkan tindakan agen dengan suara. Langsung berlaku tanpa memuat ulang model.',
    'settings.placeholder.saved': 'tersimpan — ketik untuk mengganti',
    'settings.placeholder.notSet': 'belum diatur',
    'settings.warning.plaintext': 'Keyring sistem tidak tersedia, sehingga kunci API disimpan sebagai teks biasa di folder data aplikasi (hanya dapat dibaca akun Anda). Buka kunci keyring sistem lalu simpan kembali untuk memindahkannya.',
    'settings.action.save': 'Simpan',
    'settings.action.test': 'Uji koneksi',
    'settings.provider.label': 'Penyedia',
    'settings.provider.hostedHint': 'Pilih penyedia untuk mengisi URL model secara otomatis, lalu masukkan ID model dan kunci API.',
    'settings.provider.localHint': 'Server lokal di komputer Anda. Kunci API biasanya tidak diperlukan.',
    'settings.provider.customHint': 'Masukkan URL API OpenAI-compatible Anda sendiri.'
  }
};

const i18nListeners = [];
let i18nCurrent = I18N_DEFAULT;

function i18nNormalize(code) {
  const raw = String(code || '').trim().toLowerCase().split(/[-_.]/)[0];
  return I18N_LOCALES.some(l => l.code === raw) ? raw : I18N_DEFAULT;
}

function i18nStoredLocale() {
  try { return i18nNormalize(localStorage.getItem(I18N_KEY)); } catch { return I18N_DEFAULT; }
}

function i18nGetLocale() {
  return i18nCurrent;
}

function i18nMeta(code) {
  const norm = i18nNormalize(code);
  return I18N_LOCALES.find(l => l.code === norm) || I18N_LOCALES[0];
}

function i18nLabelsMap() {
  const map = {};
  I18N_LOCALES.forEach(l => { map[l.code] = l.label; });
  return map;
}

function t(key, vars) {
  const dict = I18N_DICT[i18nCurrent] || I18N_DICT.en;
  let text = dict[key];
  if (text == null) text = I18N_DICT.en[key];
  if (text == null) text = key;
  if (vars && typeof vars === 'object') {
    Object.keys(vars).forEach(k => {
      text = text.replaceAll('{' + k + '}', String(vars[k]));
    });
  }
  return text;
}

function i18nApplyDom() {
  document.querySelectorAll('[data-i18n]').forEach(el => {
    const key = el.dataset.i18n;
    if (key) el.textContent = t(key);
  });
  document.querySelectorAll('[data-i18n-title]').forEach(el => {
    const key = el.dataset.i18nTitle;
    if (key) el.title = t(key);
  });
  document.querySelectorAll('[data-i18n-placeholder]').forEach(el => {
    const key = el.dataset.i18nPlaceholder;
    if (key) el.placeholder = t(key);
  });
  document.querySelectorAll('[data-i18n-aria-label]').forEach(el => {
    const key = el.dataset.i18nAriaLabel;
    if (key) el.setAttribute('aria-label', t(key));
  });
}

function i18nOnChange(cb) {
  if (typeof cb === 'function') i18nListeners.push(cb);
}

function i18nRegisterPack(code, entries) {
  I18N_DICT[code] = { ...I18N_DICT.en, ...entries };
}

function i18nApplyLocale(code) {
  const norm = i18nNormalize(code);
  const meta = i18nMeta(norm);
  i18nCurrent = norm;
  document.documentElement.lang = norm;
  document.documentElement.dir = meta.dir;
  try { localStorage.setItem(I18N_KEY, norm); } catch { void 0; }
  i18nApplyDom();
  i18nListeners.forEach(cb => {
    try { cb(norm, meta); } catch { void 0; }
  });
}

window.localeChanged = function (payload) {
  if (payload?.locale) i18nApplyLocale(payload.locale);
};

i18nCurrent = i18nStoredLocale();
document.documentElement.lang = i18nCurrent;
document.documentElement.dir = i18nMeta(i18nCurrent).dir;
document.addEventListener('DOMContentLoaded', () => i18nApplyLocale(i18nCurrent));
