const USAGE_SERIES = ['input', 'output', 'cache'];
const USAGE_SERIES_LABELS = { input: 'Input', output: 'Output', cache: 'Cache' };
const USAGE_DATE_SUFFIX_START = 5;
const PERCENT = 100;
const USAGE_PAGE = {
  name: 'usage',
  group: 'system',
  icon: 'chart',
  description: 'Pemakaian token per hari dan per model.',
  title: 'Pemakaian token',
  setup(view) { this.view = view; },
  open() { send({ op: 'usagePage' }); }
};

function usageTotal(counter) {
  return USAGE_SERIES.reduce((sum, key) => sum + (Number(counter?.[key]) || 0), 0);
}

function usageNumber(value) {
  return (Number(value) || 0).toLocaleString('id-ID');
}

function usageBar(day, peak) {
  const column = pgEl('div', 'pg-col');
  column.title = day.date + ': ' + usageNumber(usageTotal(day)) + ' token, ' + usageNumber(day.calls) + ' panggilan';
  const stack = pgEl('div', 'pg-stack');
  USAGE_SERIES.forEach((key) => {
    const part = pgEl('div', 'pg-seg pg-s-' + key);
    part.style.height = (peak ? (Number(day[key]) || 0) / peak * PERCENT : 0) + '%';
    stack.append(part);
  });
  column.append(stack, pgEl('span', 'pg-day', String(day.date).slice(USAGE_DATE_SUFFIX_START)));
  return column;
}

function usageChart(days) {
  const peak = Math.max(0, ...days.map(usageTotal));
  const chart = pgEl('div', 'pg-chart');
  chart.append(...days.map((day) => usageBar(day, peak)));
  const legend = pgEl('div', 'pg-legend');
  USAGE_SERIES.forEach((key) => legend.append(pgEl('span', 'pg-key pg-s-' + key, USAGE_SERIES_LABELS[key])));
  const card = pgCard('Pemakaian ' + days.length + ' hari terakhir');
  card.append(chart, legend);
  return card;
}

function usageCacheHit(counter) {
  const input = Number(counter?.input) || 0;
  const cache = Number(counter?.cache) || 0;
  if (!input) return '–';
  return Math.round(Math.min(cache / input, 1) * PERCENT) + '%';
}

function usageCells(label, counter) {
  return [label, usageNumber(counter?.input), usageNumber(counter?.output), usageNumber(counter?.cache), usageCacheHit(counter), usageNumber(counter?.calls)];
}

function usageRow(cells, tag) {
  const row = pgEl('tr');
  cells.forEach((cell) => row.append(pgEl(tag, '', cell)));
  return row;
}

function usageStat(label, value) {
  const tile = pgEl('div', 'pg-stat');
  tile.append(pgEl('span', 'pg-meta', label), pgEl('b', 'pg-stat-value', value));
  return tile;
}

function usageStats(total) {
  const grid = pgEl('div', 'pg-stats');
  grid.append(
    usageStat('Total token', usageNumber(usageTotal(total))),
    usageStat('Input', usageNumber(total?.input)),
    usageStat('Output', usageNumber(total?.output)),
    usageStat('Panggilan', usageNumber(total?.calls))
  );
  return grid;
}

function usageTable(models, total) {
  const table = pgEl('table', 'pg-table');
  table.append(usageRow(['Model', 'Input', 'Output', 'Cache', 'Cache hit', 'Panggilan'], 'th'));
  models.forEach((m) => table.append(usageRow(usageCells(m.model, m), 'td')));
  table.append(usageRow(usageCells('Total', total), 'th'));
  const card = pgCard('Per model');
  const scroller = pgEl('div', 'pg-table-wrap');
  scroller.append(table);
  card.append(scroller);
  return card;
}

window.usageRender = function (report) {
  const days = Array.isArray(report?.days) ? report.days : [];
  const models = Array.isArray(report?.models) ? report.models : [];
  const body = USAGE_PAGE.view.body;
  if (!models.length) {
    body.replaceChildren(pgEmpty('Belum ada pemakaian token', 'Pemakaian muncul setelah agent memanggil model.'));
    return;
  }
  body.replaceChildren(usageStats(report.total), usageChart(days), usageTable(models, report.total));
};

pgRegister(USAGE_PAGE);
