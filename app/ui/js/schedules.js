const SCHED_EXPR_LABELS = [
  { pattern: /^every:(\d+)s$/, label: 'Setiap $1 detik' },
  { pattern: /^every:(\d+)m$/, label: 'Setiap $1 menit' },
  { pattern: /^every:(\d+)h$/, label: 'Setiap $1 jam' },
  { pattern: /^daily:(\d{1,2}:\d{2})$/, label: 'Setiap hari pukul $1' }
];
const SCHED_FREQUENCIES = [
  { value: 'm', label: 'Setiap beberapa menit' },
  { value: 'h', label: 'Setiap beberapa jam' },
  { value: 'daily', label: 'Setiap hari pada jam tertentu' }
];
const SCHED_DEFAULT_INTERVAL = 30;
const SCHED_DEFAULT_TIME = '09:00';
const SCHED_PROMPT_REQUIRED = 'Isi perintah untuk agent dulu.';

const SCHED_PAGE = {
  name: 'schedules',
  group: 'automation',
  icon: 'calendar',
  title: 'Jadwal',
  description: 'Tugas yang dijalankan agent otomatis pada waktu tertentu.',
  jobs: [],
  formOpen: false,
  setup(view) {
    this.view = view;
    view.actions.append(pgButton('Jadwal baru', 'primary small', () => {
      this.formOpen = !this.formOpen;
      this.render();
    }, 'plus'));
  },
  open() { send({ op: 'schedList' }); },
  render() {
    const blocks = [];
    if (this.formOpen) blocks.push(schedForm());
    if (this.jobs.length) blocks.push(pgSection('Terjadwal', this.jobs.length), ...this.jobs.map(schedRow));
    else if (!this.formOpen) blocks.push(pgEmpty('Belum ada jadwal', 'Tambahkan tugas yang ingin dijalankan otomatis.', 'calendar'));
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
  const prompt = autoTextarea('Contoh: Ringkas berita teknologi hari ini');
  const frequency = autoSelect(SCHED_FREQUENCIES, 'm');
  const interval = pgInput('number', '', SCHED_DEFAULT_INTERVAL);
  interval.min = 1;
  const time = pgInput('time', '', SCHED_DEFAULT_TIME);
  const card = pgCard('Jadwal baru', 'Agent akan menjalankan perintah ini sesuai waktu yang dipilih.');
  card.append(autoForm([
    pgField('Perintah untuk agent', prompt),
    pgField('Seberapa sering', frequency),
    pgField('Jumlah', interval),
    pgField('Jam', time)
  ], 'Simpan jadwal', () => {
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
  if (job.enabled) parts.push('berikutnya ' + autoWhen(job.nextRunAt, '-'));
  if (job.lastRunAt) parts.push('terakhir ' + pgTime(job.lastRunAt));
  return parts.join(' · ');
}

function schedRow(job) {
  const toggle = pgButton(job.enabled ? 'Matikan' : 'Aktifkan', 'ghost small', () => {
    send({ op: 'schedToggle', id: job.id, enabled: !job.enabled });
  });
  const remove = pgIconButton('trash', 'Hapus jadwal', () => {
    pgConfirm('Hapus jadwal ini?', 'Jadwal tidak akan berjalan lagi.', 'Hapus', () => send({ op: 'schedRemove', id: job.id }));
  }, 'danger');
  const row = pgRow(job.prompt, schedMeta(job), [toggle, remove], 'clock');
  if (!job.enabled) row.querySelector('.pg-title').after(pgBadge('Nonaktif', 'warn'));
  return row;
}

pgRegister(SCHED_PAGE);
pgListen('schedules', payload => {
  autoReport(payload);
  if (payload && Array.isArray(payload.jobs)) SCHED_PAGE.jobs = payload.jobs;
  if (payload && payload.ok) SCHED_PAGE.formOpen = false;
  SCHED_PAGE.render();
});
