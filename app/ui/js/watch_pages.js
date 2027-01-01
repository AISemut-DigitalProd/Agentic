const WATCH_CONDITIONS = [
  { value: 'berubah', label: 'Text changes', needsValue: false },
  { value: 'mengandung', label: 'Text contains keyword', needsValue: true },
  { value: 'di bawah', label: 'Number below', needsValue: true },
  { value: 'di atas', label: 'Number above', needsValue: true }
];
const WATCH_INTERVALS = [
  { value: '900', label: 'Every 15 minutes' },
  { value: '1800', label: 'Every 30 minutes' },
  { value: '3600', label: 'Every 1 hour' },
  { value: '21600', label: 'Every 6 hours' },
  { value: '86400', label: 'Daily' }
];
const WATCH_KIND_LABELS = {
  text_changed: () => 'Text changes',
  text_contains: value => 'Contains "' + value + '"',
  number_below: value => 'Number below ' + value,
  number_above: value => 'Number above ' + value
};
const WATCH_SECONDS_PER_MINUTE = 60;
const WATCH_URL_REQUIRED = 'Enter a page URL first.';
const WATCH_SELECTOR_REQUIRED = 'Enter a CSS selector first.';
const WATCH_VALUE_REQUIRED = 'Enter a keyword or number for the condition.';

const WATCH_PAGE = {
  name: 'watch',
  group: 'automation',
  icon: 'eye',
  title: 'Watch pages',
  description: 'Periodically checks web pages and notifies you when a condition is met.',
  watches: [],
  formOpen: false,
  setup(view) {
    this.view = view;
    view.actions.append(pgButton('New watch', 'primary small', () => {
      this.formOpen = !this.formOpen;
      this.render();
    }, 'plus'));
  },
  open() { send({ op: 'watchList' }); },
  render() {
    const blocks = [];
    if (this.formOpen) blocks.push(watchForm());
    if (this.watches.length) blocks.push(pgSection('Watched', this.watches.length), ...this.watches.map(watchRow));
    else if (!this.formOpen) blocks.push(pgEmpty('No watches yet', 'Add a page to monitor, such as a product price.', 'eye'));
    this.view.body.replaceChildren(...blocks);
  }
};

function watchConditionLabel(condition) {
  const describe = WATCH_KIND_LABELS[condition.kind];
  return describe ? describe(condition.value) : condition.kind;
}

function watchIntervalLabel(seconds) {
  const known = WATCH_INTERVALS.find(item => Number(item.value) === seconds);
  return known ? known.label : 'Every ' + Math.round(seconds / WATCH_SECONDS_PER_MINUTE) + ' minutes';
}

function watchBuildCondition(kind, value) {
  const option = WATCH_CONDITIONS.find(item => item.value === kind);
  return option.needsValue ? kind + ' ' + value : kind;
}

function watchMissingField(url, selector, kind, value) {
  if (!url.value.trim()) return WATCH_URL_REQUIRED;
  if (!selector.value.trim()) return WATCH_SELECTOR_REQUIRED;
  const needsValue = WATCH_CONDITIONS.find(item => item.value === kind.value).needsValue;
  if (needsValue && !value.value.trim()) return WATCH_VALUE_REQUIRED;
  return '';
}

function watchForm() {
  const url = pgInput('url', 'https://example.com/product');
  const selector = pgInput('text', 'Example: .price or #stock');
  const kind = autoSelect(WATCH_CONDITIONS, WATCH_CONDITIONS[0].value);
  const value = pgInput('text', 'Enter keyword or number');
  const interval = autoSelect(WATCH_INTERVALS, WATCH_INTERVALS[0].value);
  const card = pgCard('Watch a new page', 'Choose the element and condition to monitor.');
  card.append(autoForm([
    pgField('Page URL', url),
    pgField('Element (CSS selector)', selector),
    pgField('Notify me when', kind),
    pgField('Nilai', value),
    pgField('Frequency', interval)
  ], 'Start watching', () => {
    const missing = watchMissingField(url, selector, kind, value);
    if (missing) return pgToast(missing, 'danger');
    send({
      op: 'watchAdd',
      url: url.value.trim(),
      selector: selector.value.trim(),
      condition: watchBuildCondition(kind.value, value.value.trim()),
      intervalSecs: Number(interval.value)
    });
  }));
  const syncValue = () => {
    value.parentElement.hidden = !WATCH_CONDITIONS.find(item => item.value === kind.value).needsValue;
  };
  kind.onchange = syncValue;
  syncValue();
  return card;
}

function watchMeta(watch) {
  const target = watch.target.kind === 'mark' ? 'mark #' + watch.target.value : watch.target.value;
  const parts = [target, watchConditionLabel(watch.condition), watchIntervalLabel(watch.interval_secs)];
  if (watch.last_value != null) parts.push('last value: ' + watch.last_value);
  if (watch.nextRunAt) parts.push('next ' + pgTime(watch.nextRunAt));
  return parts.join(' · ');
}

function watchRow(watch) {
  const check = pgButton('Check', 'ghost small', () => {
    pgToast('Checking page…');
    send({ op: 'watchCheck', id: watch.id });
  }, 'refresh');
  const remove = pgIconButton('trash', 'Delete watch', () => {
    pgConfirm('Delete this watch?', 'This page will no longer be checked.', 'Delete', () => send({ op: 'watchRemove', id: watch.id }));
  }, 'danger');
  const row = pgRow(watch.url, watchMeta(watch), [check, remove], 'eye');
  row.title = watch.url;
  return row;
}

function watchReportCheck(result) {
  if (!result.ok) {
    autoReport(result);
    return;
  }
  const text = result.triggered ? 'Condition met. Value: ' : 'Not yet met. Value: ';
  pgToast(text + result.value, result.triggered ? AUTO_TOAST_OK : '');
}

pgRegister(WATCH_PAGE);
pgListen('watches', payload => {
  autoReport(payload);
  if (payload && Array.isArray(payload.watches)) WATCH_PAGE.watches = payload.watches;
  if (payload && payload.ok) WATCH_PAGE.formOpen = false;
  WATCH_PAGE.render();
});
pgListen('watchChecked', watchReportCheck);
