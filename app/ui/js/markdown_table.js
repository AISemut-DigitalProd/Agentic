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
