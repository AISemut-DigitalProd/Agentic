const TOOL_CALL_PATTERN = /^[^\p{L}\p{N}\s]+\s*([a-z][a-z0-9_]*)\s*(?:\(([^)]*)\))?\s*:?\s*(.*)$/u;
const RESULT_ARROW = '→';
const PATH_SEPARATOR = '/';
const IMAGE_LINE_PREFIX = '🖼 membuat gambar:';

const TOOL_VERBS = {
  search_skills: ['Mencari skill', 'search'],
  session_search: ['Mencari sesi', 'search'],
  tool_search: ['Memuat alat', 'plug'],
  generate_image: ['Membuat gambar', 'edit'],
  render_html: ['Merender kartu', 'edit'],
  render_openui: ['Merender komponen', 'edit'],
  export_pdf: ['Mengekspor PDF', 'edit'],
  export_image: ['Mengekspor gambar', 'edit'],
  inspect_visual: ['Memeriksa tampilan', 'think'],
  read_file: ['Membaca file', 'note'],
  write_file: ['Menulis file', 'edit'],
  patch_file: ['Mengubah file', 'edit'],
  list_dir: ['Melihat folder', 'note'],
  run_code: ['Menjalankan kode', 'term'],
  run_command: ['Menjalankan perintah', 'term'],
  read_document: ['Membaca dokumen', 'note']
};

function toolArgument(paren, rest) {
  return [paren, rest].filter(Boolean).join(' ').trim();
}

function splitToolResult(text) {
  const arrow = text.lastIndexOf(RESULT_ARROW);
  if (arrow < 0) return [text, ''];
  return [text.slice(0, arrow).trim(), text.slice(arrow + RESULT_ARROW.length).trim()];
}

function shortToolArgument(text) {
  if (!text.startsWith(PATH_SEPARATOR)) return text;
  return text.slice(text.lastIndexOf(PATH_SEPARATOR) + 1);
}

function parseImageLine(out, s) {
  if (!s.startsWith(IMAGE_LINE_PREFIX)) return false;
  Object.assign(out, { verb: TOOL_VERBS.generate_image[0], kind: TOOL_VERBS.generate_image[1], badge: 'generate_image' });
  setStepPill(out, s.slice(IMAGE_LINE_PREFIX.length).trim());
  return true;
}

function parseToolCall(out, s) {
  if (parseImageLine(out, s)) return true;
  const match = s.match(TOOL_CALL_PATTERN);
  const known = match && TOOL_VERBS[match[1]];
  if (!known) return false;
  const [argument, result] = splitToolResult(toolArgument(match[2], match[3]));
  out.verb = known[0];
  out.kind = known[1];
  out.badge = match[1];
  if (argument) {
    const cleaned = argument.replace(/[“”"]/g, '');
    setStepPill(out, shortToolArgument(cleaned));
    if (cleaned !== out.pill) out.raw = cleaned;
  }
  if (result) out.desc = result;
  return true;
}
