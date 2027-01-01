function firstCellBlank(row) {
  return !(row[0] || '').trim();
}

function groupSpan(rows, start) {
  if (firstCellBlank(rows[start])) return 1;
  let end = start + 1;
  while (end < rows.length && firstCellBlank(rows[end])) end++;
  return end - start;
}

function groupCellHtml(rows, rowIndex) {
  const span = groupSpan(rows, rowIndex);
  const content = renderInlineMd(rows[rowIndex][0] || '');
  if (span === 1) return '<td>' + content + '</td>';
  const endsTable = rowIndex + span === rows.length ? ' class="ends-table"' : '';
  return '<td rowspan="' + span + '"' + endsTable + '>' + content + '</td>';
}

function tableRowHtml(headers, rows, rowIndex, grouped) {
  const row = rows[rowIndex];
  const cells = headers.map((_, ci) => '<td>' + renderInlineMd(row[ci] || '') + '</td>');
  if (!grouped) return '<tr>' + groupCellHtml(rows, rowIndex) + cells.slice(1).join('') + '</tr>';
  return '<tr class="grouped">' + cells.slice(1).join('') + '</tr>';
}

function tableHtml(headers, rows) {
  const head = headers.map(h => '<th>' + renderInlineMd(h) + '</th>').join('');
  let groupOpen = false;
  const body = rows.map((row, rowIndex) => {
    const grouped = groupOpen && firstCellBlank(row);
    if (!grouped) groupOpen = !firstCellBlank(row);
    return tableRowHtml(headers, rows, rowIndex, grouped);
  }).join('');
  return '<div class="table-wrap"><table class="prose-table"><thead><tr>' + head + '</tr></thead><tbody>' + body + '</tbody></table></div>';
}

function renderInlineMd(raw) {
  const codes = [];
  let s = String(raw || '').replace(/`([^`\n]+)`/g, (_, code) => {
    const idx = codes.length;
    codes.push('<code class="prose-code">' + escHtml(code) + '</code>');
    return '\u0000CODE' + idx + '\u0000';
  });
  const links = [];
  s = s.replace(/\[([^\]]+)\]\(([^)\s]+)\)/g, (full, label, href) => {
    const safe = /^(https?:\/\/|mailto:)/i.test(href) ? href : '';
    if (!safe) return full;
    const idx = links.length;
    links.push('<a class="prose-link" href="' + escHtml(safe) + '" target="_blank" rel="noopener noreferrer">' + escHtml(label) + '</a>');
    return '\u0000LINK' + idx + '\u0000';
  });
  s = escHtml(s);
  s = s.replace(/\*\*(.+?)\*\*/g, '<strong>$1</strong>');
  s = s.replace(/__(.+?)__/g, '<strong>$1</strong>');
  s = s.replace(/~~(.+?)~~/g, '<del>$1</del>');
  s = s.replace(/(^|[\s(])\*([^*\n]+?)\*(?=[\s).,!?:;]|$)/g, '$1<em>$2</em>');
  s = s.replace(/(^|[\s(])_([^_\n]+?)_(?=[\s).,!?:;]|$)/g, '$1<em>$2</em>');
  s = s.replace(/\u0000LINK(\d+)\u0000/g, (_, i) => links[Number(i)] || '');
  s = s.replace(/\u0000CODE(\d+)\u0000/g, (_, i) => codes[Number(i)] || '');
  return s;
}

const TABLE_PIPE = '|';
const TABLE_ESCAPE = '\\';
const TABLE_CODE_FENCE = '`';

function splitTableRow(line) {
  const cells = [''];
  let inCode = false;
  const row = line.trim().replace(/^\|/, '').replace(/(^|[^\\])\|$/, '$1');
  for (let i = 0; i < row.length; i++) {
    const char = row[i];
    if (char === TABLE_ESCAPE && row[i + 1] === TABLE_PIPE) {
      cells[cells.length - 1] += TABLE_PIPE;
      i++;
      continue;
    }
    if (char === TABLE_CODE_FENCE) inCode = !inCode;
    if (char === TABLE_PIPE && !inCode) cells.push('');
    else cells[cells.length - 1] += char;
  }
  return cells.map(cell => cell.trim());
}

const CODE_LANG_FALLBACK = 'teks';

function codeBlockHtml(lang, code) {
  return '<div class="code-block"><div class="code-head"><span class="code-lang">' + escHtml(lang || CODE_LANG_FALLBACK) + '</span>' +
    '<button type="button" class="code-copy" title="Salin kode">' + CHAT_ICONS.copy + '<span class="code-copy-label">' + COPY_LABELS.idle + '</span></button></div>' +
    '<pre class="code-pre"><code class="hljs">' + highlightCode(code, (lang || '').toLowerCase()) + '</code></pre></div>';
}

function renderAgentMarkdown(raw) {
  const text = String(raw || '').replace(/\r\n?/g, '\n').trim();
  if (!text) return '';
  const blocks = [];
  let src = text.replace(/```([a-zA-Z0-9_+-]*)\n?([\s\S]*?)```/g, (_, lang, code) => {
    const idx = blocks.length;
    const cleanCode = code.replace(/\n$/, '');
    blocks.push(codeBlockHtml(lang, cleanCode));
    return '\n\u0000BLK' + idx + '\u0000\n';
  });

  const lines = src.split('\n');
  const out = [];
  let i = 0;
  const splitRow = splitTableRow;
  const isSep = (line) => /^\|?\s*:?-{3,}:?\s*(\|\s*:?-{3,}:?\s*)+\|?$/.test(line.trim());

  while (i < lines.length) {
    const line = lines[i];
    const trimmed = line.trim();
    if (!trimmed) { i++; continue; }

    const blkMatch = trimmed.match(/^\u0000BLK(\d+)\u0000$/);
    if (blkMatch) {
      out.push(blocks[Number(blkMatch[1])] || '');
      i++;
      continue;
    }

    if (/^([-*_])\1{2,}$/.test(trimmed)) {
      out.push('<hr class="prose-hr">');
      i++;
      continue;
    }

    const hMatch = trimmed.match(/^(#{1,4})\s+(.+)$/);
    if (hMatch) {
      const lvl = hMatch[1].length;
      out.push('<h' + lvl + ' class="prose-h">' + renderInlineMd(hMatch[2]) + '</h' + lvl + '>');
      i++;
      continue;
    }

    if (trimmed.includes('|') && i + 1 < lines.length && isSep(lines[i + 1])) {
      const headers = splitRow(trimmed);
      i += 2;
      const rows = [];
      while (i < lines.length && lines[i].trim() && lines[i].includes('|')) {
        rows.push(splitRow(lines[i]));
        i++;
      }
      out.push(tableHtml(headers, rows));
      continue;
    }

    if (/^>\s?/.test(trimmed)) {
      const qLines = [];
      while (i < lines.length && /^>\s?/.test(lines[i].trim())) {
        qLines.push(renderInlineMd(lines[i].trim().replace(/^>\s?/, '')));
        i++;
      }
      out.push('<blockquote class="prose-quote">' + qLines.join('<br>') + '</blockquote>');
      continue;
    }

    if (/^[-*•]\s+/.test(trimmed)) {
      const items = [];
      while (i < lines.length && /^\s*[-*•]\s+/.test(lines[i])) {
        items.push('<li>' + renderInlineMd(lines[i].replace(/^\s*[-*•]\s+/, '')) + '</li>');
        i++;
      }
      out.push('<ul class="prose-list">' + items.join('') + '</ul>');
      continue;
    }

    if (/^\d+[.)]\s+/.test(trimmed)) {
      const start = parseInt(trimmed, 10);
      const items = [];
      while (i < lines.length && /^\s*\d+[.)]\s+/.test(lines[i])) {
        items.push('<li>' + renderInlineMd(lines[i].replace(/^\s*\d+[.)]\s+/, '')) + '</li>');
        i++;
      }
      const startAttr = start > 1 ? ' start="' + start + '"' : '';
      out.push('<ol class="prose-list"' + startAttr + '>' + items.join('') + '</ol>');
      continue;
    }

    const pLines = [];
    while (i < lines.length) {
      const cur = lines[i];
      const ct = cur.trim();
      if (!ct || /^\u0000BLK\d+\u0000$/.test(ct) || /^(#{1,4})\s+/.test(ct) ||
          /^([-*_])\1{2,}$/.test(ct) || /^>\s?/.test(ct) ||
          /^[-*•]\s+/.test(ct) || /^\d+[.)]\s+/.test(ct) ||
          (ct.includes('|') && i + 1 < lines.length && isSep(lines[i + 1]))) {
        break;
      }
      pLines.push(renderInlineMd(ct));
      i++;
    }
    if (pLines.length) out.push('<p class="prose-p">' + pLines.join('<br>') + '</p>');
  }
  return '<div class="prose">' + out.join('') + '</div>';
}
