const ROLLBACK_WEEKS = 52;
const ROLLBACK_MONTHS = ['Jan', 'Feb', 'Mar', 'Apr', 'May', 'Jun', 'Jul', 'Aug', 'Sep', 'Oct', 'Nov', 'Dec'];

const ROLLBACK_PAGE = {
  name: 'rollback',
  group: 'safety',
  icon: 'undo',
  title: 'Rollback',
  description: 'Restore files to their state before the agent modified them, step by step.',
  runs: [],
  expanded: null,
  selectedDate: null,
  query: '',
  checkpoints: {},
  lastReport: null,
  setup(view) {
    this.view = view;
    view.actions.append(pgButton('Reload', 'ghost small', () => this.open(), 'refresh'));
    const search = pgSearchBar('Search checkpoints across all dates (task, session, date)…', q => {
      this.query = q;
      this.render();
    });
    view.head.after(search.bar);
  },
  open() { send({ op: 'rollbackRuns' }); },
  render() {
    const blocks = [];
    if (this.lastReport) blocks.push(rollbackReportCard(this.lastReport));

    const q = (this.query || '').trim().toLowerCase();
    const byDate = rollbackGroupByDate(this.runs);
    const matchingDates = q ? rollbackMatchingDates(this.runs, q) : null;

    blocks.push(rollbackHeatmapCard(this.runs, byDate, this.selectedDate, matchingDates));

    let shownRuns = this.runs;
    let heading = 'All runs with checkpoints';
    if (q) {
      shownRuns = this.runs.filter(r => rollbackMatchesQuery(r, q));
      heading = 'Search results across all dates';
    } else if (this.selectedDate) {
      shownRuns = byDate.get(this.selectedDate) || [];
      heading = 'Checkpoints on ' + rollbackFormatDateLabel(this.selectedDate);
    }

    const headerRow = pgEl('div', 'rb-list-head');
    headerRow.append(pgSection(heading, shownRuns.length));
    if (!q && this.selectedDate) {
      headerRow.append(pgButton('Show all dates', 'ghost small', () => {
        this.selectedDate = null;
        this.render();
      }));
    }

    blocks.push(headerRow);
    if (shownRuns.length) {
      blocks.push(...shownRuns.map(rollbackRunCard));
    } else if (q) {
      blocks.push(pgEmpty('No matching checkpoints', 'No rollback runs matched "' + this.query + '" across all dates.', 'search'));
    } else if (this.selectedDate) {
      blocks.push(pgEmpty('No checkpoints on this day', 'Click another highlighted square on the heatmap or show all dates.', 'clock'));
    } else {
      blocks.push(pgEmpty('No checkpoints yet', 'Checkpoints are created automatically before the agent edits files.', 'undo'));
    }
    this.view.body.replaceChildren(...blocks);
  }
};

function rollbackToDateObj(at) {
  const n = Number(at) || 0;
  if (!n) return null;
  return new Date(n > 1e12 ? n : n * 1000);
}

function rollbackDateKey(date) {
  const y = date.getFullYear();
  const m = String(date.getMonth() + 1).padStart(2, '0');
  const d = String(date.getDate()).padStart(2, '0');
  return y + '-' + m + '-' + d;
}

function rollbackFormatDateLabel(key) {
  const parts = String(key || '').split('-').map(Number);
  if (parts.length !== 3) return key;
  return ROLLBACK_MONTHS[(parts[1] || 1) - 1] + ' ' + parts[2] + ', ' + parts[0];
}

function rollbackGroupByDate(runs) {
  const map = new Map();
  (runs || []).forEach(run => {
    const dt = rollbackToDateObj(run.at);
    if (!dt) return;
    const key = rollbackDateKey(dt);
    if (!map.has(key)) map.set(key, []);
    map.get(key).push(run);
  });
  return map;
}

function rollbackMatchesQuery(run, q) {
  const dt = rollbackToDateObj(run.at);
  const dateKey = dt ? rollbackDateKey(dt) : '';
  const dateLabel = dateKey ? rollbackFormatDateLabel(dateKey).toLowerCase() : '';
  const hay = [
    run.task || '',
    run.session || '',
    dateKey,
    dateLabel,
    pgTime(run.at) || ''
  ].join(' ').toLowerCase();
  return hay.includes(q);
}

function rollbackMatchingDates(runs, q) {
  const set = new Set();
  (runs || []).forEach(r => {
    if (!rollbackMatchesQuery(r, q)) return;
    const dt = rollbackToDateObj(r.at);
    if (dt) set.add(rollbackDateKey(dt));
  });
  return set;
}

function rollbackLevel(points, maxPoints) {
  if (!points || points <= 0) return 0;
  if (maxPoints <= 1) return 4;
  const ratio = points / maxPoints;
  if (ratio <= 0.25) return 1;
  if (ratio <= 0.5) return 2;
  if (ratio <= 0.75) return 3;
  return 4;
}

function rollbackHeatmapCard(runs, byDate, selectedDate, matchingDates) {
  const card = pgCard();
  const totalCheckpoints = runs.reduce((sum, r) => sum + (Number(r.checkpoints) || 0), 0);
  let maxPoints = 0;
  const pointsByDate = new Map();
  byDate.forEach((dayRuns, key) => {
    const pts = dayRuns.reduce((sum, r) => sum + (Number(r.checkpoints) || 0), 0);
    pointsByDate.set(key, pts);
    if (pts > maxPoints) maxPoints = pts;
  });

  const head = pgEl('div', 'rb-hm-head');
  const titleWrap = pgEl('div', 'rb-hm-titles');
  titleWrap.append(
    pgEl('h3', 'pg-card-title', 'Checkpoint activity'),
    pgEl('span', 'pg-meta', totalCheckpoints + ' checkpoints across ' + runs.length + ' run(s) · ' + byDate.size + ' active day(s)')
  );
  head.append(titleWrap);
  if (selectedDate) {
    head.append(pgBadge('Selected: ' + rollbackFormatDateLabel(selectedDate), 'acc'));
  }

  // Build 52-week calendar ending today (columns = weeks, rows = Sun..Sat)
  const today = new Date();
  today.setHours(0, 0, 0, 0);
  const start = new Date(today);
  start.setDate(today.getDate() - (ROLLBACK_WEEKS * 7 - 1) - today.getDay());

  const weeks = [];
  const monthLabels = [];
  let lastMonth = -1;
  const cursor = new Date(start);
  while (cursor <= today || cursor.getDay() !== 0) {
    const col = [];
    const colMonth = cursor.getMonth();
    if (colMonth !== lastMonth) {
      monthLabels.push({ col: weeks.length, label: ROLLBACK_MONTHS[colMonth] });
      lastMonth = colMonth;
    }
    for (let dow = 0; dow < 7; dow++) {
      const cellDate = new Date(cursor);
      const isFuture = cellDate > today;
      col.push({ date: cellDate, key: rollbackDateKey(cellDate), isFuture });
      cursor.setDate(cursor.getDate() + 1);
    }
    weeks.push(col);
    if (weeks.length >= ROLLBACK_WEEKS + 1) break;
  }

  const scroller = pgEl('div', 'rb-hm-scroll');
  const inner = pgEl('div', 'rb-hm-inner');

  const monthsRow = pgEl('div', 'rb-hm-months');
  monthsRow.style.gridTemplateColumns = '26px repeat(' + weeks.length + ', 13px)';
  monthsRow.append(pgEl('span', ''));
  const monthMap = new Map(monthLabels.map(m => [m.col, m.label]));
  for (let i = 0; i < weeks.length; i++) {
    monthsRow.append(pgEl('span', 'rb-hm-month', monthMap.get(i) || ''));
  }

  const body = pgEl('div', 'rb-hm-body');
  const daysCol = pgEl('div', 'rb-hm-days');
  ['', 'Mon', '', 'Wed', '', 'Fri', ''].forEach(lbl => daysCol.append(pgEl('span', '', lbl)));

  const grid = pgEl('div', 'rb-hm-grid');
  grid.style.gridTemplateColumns = 'repeat(' + weeks.length + ', 13px)';

  weeks.forEach(col => {
    const weekEl = pgEl('div', 'rb-hm-week');
    col.forEach(cell => {
      if (cell.isFuture) {
        const spacer = pgEl('span', 'rb-cell future');
        weekEl.append(spacer);
        return;
      }
      const pts = pointsByDate.get(cell.key) || 0;
      const runCount = (byDate.get(cell.key) || []).length;
      const lvl = rollbackLevel(pts, maxPoints);
      const btn = document.createElement('button');
      btn.type = 'button';
      btn.className = 'rb-cell lv-' + lvl +
        (selectedDate === cell.key ? ' selected' : '') +
        (matchingDates ? (matchingDates.has(cell.key) ? ' match' : ' dim') : '');
      const tip = rollbackFormatDateLabel(cell.key) + (pts ? ' · ' + runCount + ' run(s) · ' + pts + ' checkpoint(s)' : ' · No checkpoints');
      btn.title = tip;
      btn.setAttribute('aria-label', tip);
      btn.setAttribute('aria-pressed', String(selectedDate === cell.key));
      btn.onclick = () => {
        ROLLBACK_PAGE.query = '';
        const inp = document.querySelector('#pane-rollback .dl-search');
        if (inp) inp.value = '';
        ROLLBACK_PAGE.selectedDate = ROLLBACK_PAGE.selectedDate === cell.key ? null : cell.key;
        ROLLBACK_PAGE.render();
      };
      weekEl.append(btn);
    });
    grid.append(weekEl);
  });

  body.append(daysCol, grid);
  inner.append(monthsRow, body);
  scroller.append(inner);

  const foot = pgEl('div', 'rb-hm-foot');
  foot.append(pgEl('span', 'pg-meta', 'Click any square to inspect checkpoints from that day.'));
  const legend = pgEl('div', 'rb-hm-legend');
  legend.append(pgEl('span', '', 'Less'));
  [0, 1, 2, 3, 4].forEach(lvl => legend.append(pgEl('span', 'rb-cell leg lv-' + lvl)));
  legend.append(pgEl('span', '', 'More'));
  foot.append(legend);

  card.append(head, scroller, foot);
  return card;
}

function rollbackToggleRun(run) {
  const closing = ROLLBACK_PAGE.expanded === run.session;
  ROLLBACK_PAGE.expanded = closing ? null : run.session;
  if (!closing) send({ op: 'listCheckpoints', session: run.session });
  ROLLBACK_PAGE.render();
}

function rollbackRunCard(run) {
  const open = ROLLBACK_PAGE.expanded === run.session;
  const meta = [pgTime(run.at), run.checkpoints + ' restore point(s)'].filter(Boolean).join(' · ');
  const toggle = pgButton(open ? 'Close' : 'View points', 'ghost small', () => rollbackToggleRun(run));
  const card = pgCard();
  card.append(pgRow(run.task || 'Untitled run', meta, [toggle], 'undo'));
  if (open) card.append(...rollbackStepRows(run));
  return card;
}

function rollbackStepRows(run) {
  const entries = ROLLBACK_PAGE.checkpoints[run.session];
  if (!entries) return [pgEl('span', 'pg-meta', 'Loading…')];
  return entries.map(entry => rollbackStepRow(run, entry));
}

function rollbackStepRow(run, entry) {
  const restore = pgButton('Restore', 'danger small', () => {
    pgConfirm(
      'Restore to before step ' + entry.step + '?',
      'Files modified since that step will be restored. Later changes will be lost.',
      'Restore',
      () => send({ op: 'rollbackToStep', session: run.session, step: entry.step })
    );
  });
  return pgRow('Before step ' + entry.step, entry.files.length + ' file(s) protected', [restore], 'clock');
}

function rollbackReportCard(report) {
  const card = pgCard('Restore result', 'Step ' + report.step);
  const stats = pgEl('div', 'pg-stats');
  stats.append(
    pgStat('Restored', report.report.restored.length, 'ok'),
    pgStat('Removed', report.report.removed.length),
    pgStat('Failed', report.report.failed.length, report.report.failed.length ? 'danger' : ''),
    pgStat('Irreversible', report.report.cannot_undo.length, report.report.cannot_undo.length ? 'warn' : '')
  );
  card.append(stats);
  return card;
}

pgRegister(ROLLBACK_PAGE);
pgListen('rollbackRuns', payload => {
  ROLLBACK_PAGE.runs = payload && Array.isArray(payload.runs) ? payload.runs : [];
  ROLLBACK_PAGE.render();
});
pgListen('checkpointList', payload => {
  autoReport(payload);
  if (payload && payload.ok) ROLLBACK_PAGE.checkpoints[payload.session] = payload.checkpoints;
  ROLLBACK_PAGE.render();
});
pgListen('rollbackResult', payload => {
  autoReport(payload, 'Files restored.');
  if (payload && payload.ok) ROLLBACK_PAGE.lastReport = payload;
  ROLLBACK_PAGE.render();
});
