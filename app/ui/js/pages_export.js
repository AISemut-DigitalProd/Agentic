const EXPORT_DEFAULT_PATH = 'mochiagent-sessions.jsonl';
const EXPORT_PRIVACY_NOTE = 'Export files contain conversations and agent steps. Review before sharing. Images are excluded unless enabled below.';

const EXPORT_PAGE = {
  name: 'export',
  group: 'system',
  icon: 'download',
  title: 'Export sessions',
  description: 'Save agent session history to a single file.',
  setup(view) {
    this.view = view;
    this.result = pgEl('div', 'pg-stack-list');
    view.body.append(this.buildPrivacy(), this.buildForm(), this.result);
  },
  buildPrivacy() {
    const card = pgCard('Privasi');
    card.append(pgEl('div', 'pg-status sys-warn', EXPORT_PRIVACY_NOTE));
    return card;
  },
  buildForm() {
    const card = pgCard('Export options', 'Choose destination file and what to include.');
    this.out = pgInput('text', EXPORT_DEFAULT_PATH, EXPORT_DEFAULT_PATH);
    this.session = pgInput('text', 'blank = all sessions');
    this.screenshots = pgToggle('Include screenshots', 'Page snapshots seen by the agent.');
    this.images = pgToggle('Include message images', 'Images you attached in chat.');
    this.force = pgToggle('Overwrite existing file', 'Keep off to protect existing files.');
    card.append(
      pgField('Output path', this.out, 'Filename only saves to your home directory. Example: ~/export.jsonl'),
      pgField('Session ID', this.session, 'Optional: enter one session ID to export.'),
      this.screenshots.row, this.images.row, this.force.row,
      pgButton('Export', 'primary', () => this.run(), 'download')
    );
    return card;
  },
  run() {
    const out = this.out.value.trim();
    if (!out) return pgToast('Enter an output path first.', 'danger');
    send({
      op: 'exportTrajectory',
      out,
      session: this.session.value.trim() || null,
      screenshots: this.screenshots.input.checked,
      messageImages: this.images.input.checked,
      force: this.force.input.checked
    });
  },
  open() { this.result.replaceChildren(); }
};

function exportRender(result) {
  if (!result || result.ok === false) {
    EXPORT_PAGE.result.replaceChildren(pgEl('div', 'pg-status pg-error', String(result?.error || 'Export failed.')));
    return;
  }
  const report = result.report;
  const stats = pgEl('div', 'pg-stats');
  stats.append(pgStat('Exported', report.exported, 'ok'), pgStat('Skipped', report.skipped));
  EXPORT_PAGE.result.replaceChildren(stats, pgRow('Saved to', report.output, [], 'download'));
}

pgRegister(EXPORT_PAGE);
pgListen('trajectoryExport', exportRender);
