const SLASH_PREFIX = '/';
const SLASH_ITEM_CLASS = 'mention-item slash-item';
const SLASH_NO_REPLY = 'Belum ada jawaban untuk disalin.';
const SLASH_NO_PROMPT = 'Belum ada pesan untuk dikirim ulang.';
const SLASH_COPIED = 'Jawaban terakhir disalin.';

let lastSentPrompt = '';

const SLASH_COMMANDS = [
  { name: 'new', hint: 'Mulai chat baru', run: () => document.getElementById('agentNew').click() },
  { name: 'stop', hint: 'Hentikan agen yang sedang bekerja', run: () => send({ op: 'agentStop' }) },
  { name: 'compact', hint: 'Ringkas riwayat percakapan sekarang', run: () => send({ op: 'agentCompact' }) },
  { name: 'retry', hint: 'Kirim ulang pesan terakhir', run: slashRetry },
  { name: 'model', hint: 'Pilih model untuk chat ini', run: () => document.getElementById('modelBtn').click() },
  { name: 'models', hint: 'Kelola penyedia, API key, dan model', run: () => shellOpenByName('models') },
  { name: 'settings', hint: 'Buka pengaturan', run: () => shellOpenByName('settings') },
  { name: 'skills', hint: 'Lihat dan kelola skill', run: () => shellOpenByName('skills') },
  { name: 'memory', hint: 'Cari di memori agen', run: () => shellOpenByName('memsearch') },
  { name: 'history', hint: 'Riwayat percakapan', run: () => shellOpenByName('history') },
  { name: 'usage', hint: 'Pemakaian token dan biaya', run: () => shellOpenByName('usage') },
  { name: 'copy', hint: 'Salin jawaban terakhir', run: slashCopy },
  { name: 'help', hint: 'Tampilkan semua perintah', run: () => slashShowMenu(SLASH_COMMANDS) }
];

function slashRetry() {
  if (!lastSentPrompt) return slashNotice(SLASH_NO_PROMPT);
  submitPrompt(lastSentPrompt);
}

function slashCopy() {
  const replies = document.querySelectorAll('#chat .reply');
  const last = replies[replies.length - 1];
  if (!last) return slashNotice(SLASH_NO_REPLY);
  navigator.clipboard.writeText(last.innerText).then(() => slashNotice(SLASH_COPIED));
}

function slashNotice(text) {
  if (typeof pgToast === 'function') pgToast(text);
}

function slashQuery(value) {
  if (!value.startsWith(SLASH_PREFIX) || /\s/.test(value)) return null;
  return value.slice(SLASH_PREFIX.length).toLowerCase();
}

function slashMatches(query) {
  return SLASH_COMMANDS.filter(command => command.name.startsWith(query));
}

function slashMenu() {
  return document.getElementById('mentionMenu');
}

function slashHideMenu() {
  const box = slashMenu();
  if (box.dataset.mode === 'slash') box.hidden = true;
}

function slashShowMenu(commands) {
  const box = slashMenu();
  box.replaceChildren(...commands.map(slashButton));
  box.dataset.mode = 'slash';
  box.hidden = commands.length === 0;
}

function slashButton(command) {
  const button = document.createElement('button');
  button.type = 'button';
  button.className = SLASH_ITEM_CLASS;
  button.innerHTML = '<b>' + SLASH_PREFIX + escHtml(command.name) + '</b><span>' + escHtml(command.hint) + '</span>';
  button.onclick = () => slashRun(command);
  return button;
}

function slashRun(command) {
  const prompt = document.getElementById('prompt');
  prompt.value = '';
  prompt.style.height = '';
  slashHideMenu();
  command.run();
}

function runSlashCommand(text) {
  const query = slashQuery(text);
  if (query === null) return false;
  const exact = SLASH_COMMANDS.find(command => command.name === query);
  const matches = slashMatches(query);
  const command = exact || (matches.length === 1 ? matches[0] : null);
  if (!command) return false;
  slashRun(command);
  return true;
}

function rememberSentPrompt(text) {
  if (text) lastSentPrompt = text;
}

document.getElementById('prompt').addEventListener('input', function () {
  const query = slashQuery(this.value);
  if (query === null) return slashHideMenu();
  slashShowMenu(slashMatches(query));
});
