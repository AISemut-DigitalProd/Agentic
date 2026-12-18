const USAGE_SERIES = ['input', 'output', 'cache'];
const USAGE_DATE_SUFFIX_START = 5;
const PERCENT = 100;
const USAGE_PAGE = {
  name: 'usage',
  title: 'Token usage',
  setup(view) { this.view = view; },
  open() { send({ op: 'usagePage' }); }
};

function usageTotal(counter) {
  return USAGE_SERIES.reduce((sum, key) => sum + (Number(counter?.[key]) || 0), 0);
}

function usageNumber(value) {
  return (Number(value) || 0).toLocaleString();
}

function usageBar(day, peak) {
  const column = pgEl('div', 'pg-col');
  column.title = day.date + ': ' + usageNumber(usageTotal(day)) + ' tokens, ' + usageNumber(day.calls) + ' calls';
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
  USAGE_SERIES.forEach((key) => legend.append(pgEl('span', 'pg-key pg-s-' + key, key)));
  return [chart, legend];
}

function usageRow(cells, tag) {
  const row = pgEl('tr');
  cells.forEach((cell) => row.append(pgEl(tag, '', cell)));
  return row;
}

function usageTable(models, total) {
  const table = pgEl('table', 'pg-table');
  table.append(usageRow(['Model', 'Input', 'Output', 'Cache', 'Calls'], 'th'));
  models.forEach((m) => table.append(usageRow([m.model, usageNumber(m.input), usageNumber(m.output), usageNumber(m.cache), usageNumber(m.calls)], 'td')));
  table.append(usageRow(['Total', usageNumber(total?.input), usageNumber(total?.output), usageNumber(total?.cache), usageNumber(total?.calls)], 'th'));
  return table;
}

window.usageRender = function (report) {
  const days = Array.isArray(report?.days) ? report.days : [];
  const models = Array.isArray(report?.models) ? report.models : [];
  const body = USAGE_PAGE.view.body;
  if (!models.length) {
    body.replaceChildren(pgEmpty('No token usage yet', 'Usage appears after the agent calls a model.'));
    return;
  }
  body.replaceChildren(
    pgEl('div', 'pg-section', 'Last ' + days.length + ' days'), ...usageChart(days),
    pgEl('div', 'pg-section', 'By model'), usageTable(models, report.total)
  );
};

pgRegister(USAGE_PAGE);
