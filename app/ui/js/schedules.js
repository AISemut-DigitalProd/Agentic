const SCHED_EXPR_LABELS = [
  { pattern: /^every:(\d+)s$/, label: 'Every $1 seconds' },
  { pattern: /^every:(\d+)m$/, label: 'Every $1 minutes' },
  { pattern: /^every:(\d+)h$/, label: 'Every $1 hours' },
  { pattern: /^daily:(\d{1,2}:\d{2})$/, label: 'Daily at $1' }
];
const SCHED_FREQUENCIES = [
  { value: 'm', label: 'Every few minutes' },
  { value: 'h', label: 'Every few hours' },
  { value: 'daily', label: 'Daily at a set time' }
];
const SCHED_DEFAULT_INTERVAL = 30;
const SCHED_DEFAULT_TIME = '09:00';
const SCHED_PROMPT_REQUIRED = 'Enter a prompt for the agent first.';

const SCHED_PAGE = {
  name: 'schedules',
  group: 'automation',
  icon: 'calendar',
  title: 'Schedules',
  description: 'Tasks the agent runs automatically on a schedule.',
  jobs: [],
  formOpen: false,
  setup(view) {
    this.view = view;
    view.actions.append(pgButton('New schedule', 'primary small', () => {
      this.formOpen = !this.formOpen;
      this.render();
    }, 'plus'));
  },
  open() { send({ op: 'schedList' }); },
  render() {
    const blocks = [];
    if (this.formOpen) blocks.push(schedForm());
    if (this.jobs.length) blocks.push(pgSection('Scheduled', this.jobs.length), ...this.jobs.map(schedRow));
    else if (!this.formOpen) blocks.push(pgEmpty('No schedules yet', 'Add a task to run automatically.', 'calendar'));
    this.view.body.replaceChildren(...blocks);
  }
};

function schedDescribe(expr) {
  const match = SCHED_EXPR_LABELS.find(item => item.pattern.test(expr));
  return match ? expr.replace(match.pattern, match.label) : expr;
}

function schedBuildExpr(frequency, interval, time) {
  if (frequency === 'daily') return 'daily:' + time;
  return 'every:' + interval + frequency;
}

function schedForm() {
  const prompt = autoTextarea('Example: Summarize today\'s tech news');
  const frequency = autoSelect(SCHED_FREQUENCIES, 'm');
  const interval = pgInput('number', '', SCHED_DEFAULT_INTERVAL);
  interval.min = 1;
  const time = pgInput('time', '', SCHED_DEFAULT_TIME);
  const card = pgCard('New schedule', 'The agent will run this prompt at the chosen time.');
  card.append(autoForm([
    pgField('Prompt for agent', prompt),
    pgField('Frequency', frequency),
    pgField('Jumlah', interval),
    pgField('Time', time)
  ], 'Save schedule', () => {
    if (!prompt.value.trim()) return pgToast(SCHED_PROMPT_REQUIRED, 'danger');
    const expr = schedBuildExpr(frequency.value, interval.value, time.value);
    send({ op: 'schedAdd', expr, prompt: prompt.value.trim() });
  }));
  const syncVisibility = () => {
    const daily = frequency.value === 'daily';
    interval.parentElement.hidden = daily;
    interval.disabled = daily;
    time.parentElement.hidden = !daily;
    time.disabled = !daily;
  };
  frequency.onchange = syncVisibility;
  syncVisibility();
  return card;
}

function schedMeta(job) {
  const parts = [schedDescribe(job.expr)];
  if (job.enabled) parts.push('next ' + autoWhen(job.nextRunAt, '-'));
  if (job.lastRunAt) parts.push('last ' + pgTime(job.lastRunAt));
  return parts.join(' · ');
}

function schedRow(job) {
  const toggle = pgButton(job.enabled ? 'Disable' : 'Enable', 'ghost small', () => {
    send({ op: 'schedToggle', id: job.id, enabled: !job.enabled });
  });
  const remove = pgIconButton('trash', 'Delete schedule', () => {
    pgConfirm('Delete this schedule?', 'This schedule will no longer run.', 'Delete', () => send({ op: 'schedRemove', id: job.id }));
  }, 'danger');
  const row = pgRow(job.prompt, schedMeta(job), [toggle, remove], 'clock');
  if (!job.enabled) row.querySelector('.pg-title').after(pgBadge('Disabled', 'warn'));
  return row;
}

pgRegister(SCHED_PAGE);
pgListen('schedules', payload => {
  autoReport(payload);
  if (payload && Array.isArray(payload.jobs)) SCHED_PAGE.jobs = payload.jobs;
  if (payload && payload.ok) SCHED_PAGE.formOpen = false;
  SCHED_PAGE.render();
});
