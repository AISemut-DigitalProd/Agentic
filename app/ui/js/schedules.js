const SCHED_DAYS = [
  ['mon', 'Mon'], ['tue', 'Tue'], ['wed', 'Wed'], ['thu', 'Thu'],
  ['fri', 'Fri'], ['sat', 'Sat'], ['sun', 'Sun']
];
const SCHED_DAY_LABELS = Object.fromEntries(SCHED_DAYS);
const SCHED_FREQUENCIES = [
  { value: 'weekly', label: 'Specific days & time' },
  { value: 'daily', label: 'Daily at a set time' },
  { value: 'm', label: 'Every few minutes' },
  { value: 'h', label: 'Every few hours' }
];
const SCHED_ACTIONS = [
  { value: 'open_url', label: 'Open URL', t: 'https://portal.example.com', v: 'Wait until page loads (optional)' },
  { value: 'condition', label: 'IF / Condition', t: 'e.g. Already logged into dashboard?', v: 'Expected text / element clue' },
  { value: 'sso_login', label: 'SSO Login', t: 'SSO URL or Login button label', v: 'reuse-session (do not put passwords)' },
  { value: 'pause_user', label: 'Pause & Ask User', t: 'OTP / MFA / CAPTCHA check', v: 'Message to show user' },
  { value: 'click', label: 'Click menu / button', t: 'Menu or button text / selector', v: 'Optional exact match' },
  { value: 'fill', label: 'Fill form field', t: 'Field label / name / selector', v: 'Value to type' },
  { value: 'select', label: 'Select dropdown', t: 'Dropdown label / selector', v: 'Option text to choose' },
  { value: 'wait', label: 'Wait / Delay', t: 'Text or element to wait for', v: 'Seconds (e.g. 5)' },
  { value: 'press', label: 'Press key', t: 'Target input (optional)', v: 'Enter, Tab, Escape…' },
  { value: 'assert_text', label: 'Verify result', t: 'Success text expected on page', v: 'Optional check note' },
  { value: 'notify', label: 'Notify / Done', t: 'Summary title', v: 'Report message' },
  { value: 'prompt', label: 'Custom instruction', t: 'Section or context (optional)', v: 'Detailed step instruction' }
];
const SCHED_ACTION_MAP = Object.fromEntries(SCHED_ACTIONS.map(a => [a.value, a]));
const SCHED_TPL_SSO = {
  nodes: [
    { id: 'n1', action: 'open_url', label: 'Open Portal', target: 'https://sso.example.com', value: '', note: 'Start at login or dashboard URL' },
    { id: 'n2', action: 'condition', label: 'Session Valid?', target: 'Already logged in / dashboard visible', value: '', note: 'Branch TRUE skips login' },
    { id: 'n3', action: 'sso_login', label: 'SSO Login', target: 'Sign in with SSO', value: 'reuse-session', note: 'Reuse active session; never hardcode passwords' },
    { id: 'n4', action: 'condition', label: 'OTP / CAPTCHA?', target: 'MFA prompt, password, or CAPTCHA shown', value: '', note: 'Stop automatically if security check appears' },
    { id: 'n5', action: 'pause_user', label: 'Ask User', target: 'Complete OTP / Login', value: 'Please complete login in the browser then resume.', note: '' },
    { id: 'n6', action: 'click', label: 'Open Menu', target: 'Menu → Target Form', value: '', note: 'Click required submenus' },
    { id: 'n7', action: 'fill', label: 'Fill Form', target: 'Form field name', value: 'Value to submit', note: 'Double-check label before typing' },
    { id: 'n8', action: 'click', label: 'Submit', target: 'Submit', value: '', note: 'Ask confirmation if irreversible' },
    { id: 'n9', action: 'assert_text', label: 'Verify Success', target: 'Success', value: '', note: 'Confirm submission receipt' },
    { id: 'n10', action: 'notify', label: 'Report Done', target: 'Summary', value: 'Form submitted successfully.', note: '' }
  ],
  edges: [
    { id: 'e1', from: 'n1', to: 'n2', branch: 'next' },
    { id: 'e2', from: 'n2', to: 'n6', branch: 'true' },
    { id: 'e3', from: 'n2', to: 'n3', branch: 'false' },
    { id: 'e4', from: 'n3', to: 'n4', branch: 'next' },
    { id: 'e5', from: 'n4', to: 'n5', branch: 'true' },
    { id: 'e6', from: 'n4', to: 'n6', branch: 'false' },
    { id: 'e7', from: 'n5', to: 'n6', branch: 'next' },
    { id: 'e8', from: 'n6', to: 'n7', branch: 'next' },
    { id: 'e9', from: 'n7', to: 'n8', branch: 'next' },
    { id: 'e10', from: 'n8', to: 'n9', branch: 'next' },
    { id: 'e11', from: 'n9', to: 'n10', branch: 'next' }
  ]
};
const SCHED_TPL_FORM = {
  nodes: [
    { id: 'n1', action: 'open_url', label: 'Open Form', target: 'https://example.com/form', value: '', note: '' },
    { id: 'n2', action: 'fill', label: 'Fill Field', target: 'Field label', value: 'Input value', note: '' },
    { id: 'n3', action: 'click', label: 'Submit', target: 'Submit', value: '', note: '' },
    { id: 'n4', action: 'assert_text', label: 'Verify', target: 'Thank you', value: '', note: 'Report confirmation message' }
  ],
  edges: [
    { id: 'e1', from: 'n1', to: 'n2', branch: 'next' },
    { id: 'e2', from: 'n2', to: 'n3', branch: 'next' },
    { id: 'e3', from: 'n3', to: 'n4', branch: 'next' }
  ]
};

const SCHED_PAGE = {
  name: 'schedules',
  group: 'automation',
  icon: 'calendar',
  title: 'Schedules',
  description: 'Run prompts or multi-step workflows (SSO, menus, forms) on specific days and times.',
  jobs: [],
  query: '',
  page: 1,
  pageSize: 10,
  formOpen: false,
  editingId: null,
  draft: null,
  viewMode: 'canvas',
  expanded: new Set(),
  setup(view) {
    this.view = view;
    const search = pgSearchBar('Search schedules, URLs, or steps…', q => {
      this.query = q.toLowerCase();
      this.page = 1;
      this.render();
    });
    view.head.after(search.bar);
    view.actions.append(pgButton('New schedule', 'primary small', () => {
      if (this.formOpen && !this.editingId) {
        this.formOpen = false;
      } else {
        this.startNew();
      }
      this.render();
    }, 'plus'));
  },
  open() { send({ op: 'schedList' }); },
  startNew() {
    this.editingId = null;
    this.formOpen = true;
    this.viewMode = 'canvas';
    this.draft = {
      name: '', startUrl: '', prompt: '', frequency: 'weekly',
      interval: 30, time: '09:00', times: '08:30', days: ['mon', 'tue', 'wed', 'thu', 'fri'],
      workflow: [], edges: []
    };
  },
  startEdit(job) {
    const parsed = schedParseExpr(job.expr);
    this.editingId = job.id;
    this.formOpen = true;
    this.viewMode = 'canvas';
    this.draft = {
      jobId: job.id,
      name: job.name || '',
      startUrl: job.startUrl || '',
      prompt: job.prompt || '',
      frequency: parsed.frequency,
      interval: parsed.interval,
      time: parsed.time,
      times: parsed.times,
      days: parsed.days,
      workflow: (Array.isArray(job.workflow) ? job.workflow : []).map((s, i) => ({
        id: s.id || ('n' + (i + 1)),
        action: s.action || 'click',
        label: s.label || '',
        target: s.target || '',
        value: s.value || '',
        note: s.note || '',
        x: typeof s.x === 'number' ? s.x : undefined,
        y: typeof s.y === 'number' ? s.y : undefined
      })),
      edges: (Array.isArray(job.edges) ? job.edges : []).map(e => ({ ...e }))
    };
    this.render();
    this.view.body.scrollIntoView({ behavior: 'smooth', block: 'start' });
  },
  render() {
    const blocks = [];
    if (this.formOpen && this.draft) blocks.push(schedFormCard(this.draft, Boolean(this.editingId)));
    const q = this.query || '';
    const filtered = this.jobs.filter(job => {
      if (!q) return true;
      const stepText = (job.workflow || []).map(s => [s.action, s.target, s.value, s.note].join(' ')).join(' ');
      return [job.name, job.prompt, job.startUrl, job.expr, schedDescribe(job.expr), stepText]
        .join(' ').toLowerCase().includes(q);
    });
    if (!this.jobs.length && !this.formOpen) {
      blocks.push(pgEmpty('No schedules yet', 'Create a schedule or multi-step SSO/form workflow to run automatically.', 'calendar'));
    } else if (!filtered.length && this.jobs.length) {
      blocks.push(pgEmpty('No matching schedules', 'Try another keyword.', 'search'));
    } else if (filtered.length) {
      const slice = pgPageSlice(filtered, this.page, this.pageSize);
      this.page = slice.page;
      const listCard = pgCard();
      listCard.append(pgSection('Scheduled workflows & tasks', filtered.length), ...slice.items.map(schedRow));
      listCard.append(pgPagerBar(slice, p => { this.page = p; this.render(); }, n => { this.pageSize = n; this.page = 1; this.render(); }, [10, 20, 50]));
      blocks.push(listCard);
    }
    this.view.body.replaceChildren(...blocks);
  }
};

function schedParseExpr(expr) {
  const s = String(expr || '').trim().toLowerCase();
  const base = { frequency: 'weekly', interval: 30, time: '09:00', times: '08:30', days: ['mon', 'tue', 'wed', 'thu', 'fri'] };
  const em = s.match(/^every:(\d+)([mh])$/);
  if (em) return { ...base, frequency: em[2], interval: Number(em[1]) || 30 };
  const dm = s.match(/^daily:(\d{1,2}:\d{2})$/);
  if (dm) return { ...base, frequency: 'daily', time: dm[1] };
  const wm = s.match(/^(?:weekly|days):([^@]+)@(.+)$/);
  if (wm) {
    let days = wm[1].split(',').map(d => d.trim()).filter(Boolean);
    if (days.includes('weekdays')) days = ['mon', 'tue', 'wed', 'thu', 'fri'];
    else if (days.includes('weekend')) days = ['sat', 'sun'];
    return { ...base, frequency: 'weekly', days: days.length ? days : base.days, times: wm[2].split(',').map(t => t.trim()).filter(Boolean).join(', ') };
  }
  return base;
}

function schedDescribe(expr) {
  const s = String(expr || '').trim().toLowerCase();
  const wm = s.match(/^(?:weekly|days):([^@]+)@(.+)$/);
  if (wm) {
    const days = wm[1].split(',').map(d => SCHED_DAY_LABELS[d.trim()] || d.trim().toUpperCase()).join(', ');
    return days + ' at ' + wm[2].split(',').map(t => t.trim()).join(', ');
  }
  const dm = s.match(/^daily:(\d{1,2}:\d{2})$/);
  if (dm) return 'Daily at ' + dm[1];
  const em = s.match(/^every:(\d+)([smh])$/);
  if (em) return 'Every ' + em[1] + ' ' + ({ s: 'sec', m: 'min', h: 'hr' }[em[2]] || em[2]);
  return expr;
}

function schedBuildExpr(d) {
  if (d.frequency === 'daily') return 'daily:' + (d.time || '09:00');
  if (d.frequency === 'weekly') {
    const days = (d.days || []).join(',');
    const times = String(d.times || '').split(',').map(t => t.trim()).filter(Boolean).join(',');
    return 'weekly:' + days + '@' + times;
  }
  return 'every:' + Math.max(1, Number(d.interval) || 30) + d.frequency;
}

function schedFormCard(d, isEdit) {
  const card = pgCard(isEdit ? 'Edit schedule & workflow' : 'New schedule & workflow', 'Set specific days/times and define detailed steps (SSO login, menu clicks, form fills).');
  const nameIn = pgInput('text', 'e.g. Daily Portal Check-in', d.name);
  nameIn.oninput = () => { d.name = nameIn.value; };
  const urlIn = pgInput('url', 'https://portal.example.com (optional)', d.startUrl);
  urlIn.oninput = () => { d.startUrl = urlIn.value; };
  const topGrid = pgEl('div', 'pg-grid');
  topGrid.append(pgField('Workflow name', nameIn), pgField('Start URL', urlIn));

  const freqSel = autoSelect(SCHED_FREQUENCIES, d.frequency);
  const intIn = pgInput('number', '', d.interval);
  intIn.min = 1;
  intIn.oninput = () => { d.interval = intIn.value; };
  const dailyTimeIn = pgInput('time', '', d.time);
  dailyTimeIn.oninput = () => { d.time = dailyTimeIn.value; };

  const weeklyBox = pgEl('div', 'sched-weekly');
  const dayRow = pgEl('div', 'sched-days');
  const renderDays = () => {
    dayRow.replaceChildren(...SCHED_DAYS.map(([code, label]) => {
      const on = d.days.includes(code);
      const b = pgEl('button', 'ob-chip' + (on ? ' on' : ''), label);
      b.type = 'button';
      b.onclick = () => {
        d.days = on ? d.days.filter(x => x !== code) : [...d.days, code];
        renderDays();
      };
      return b;
    }));
    [
      ['Weekdays', ['mon', 'tue', 'wed', 'thu', 'fri']],
      ['Weekend', ['sat', 'sun']],
      ['Every day', SCHED_DAYS.map(x => x[0])]
    ].forEach(([lbl, set]) => {
      const p = pgButton(lbl, 'ghost small', () => { d.days = [...set]; renderDays(); });
      dayRow.append(p);
    });
  };
  renderDays();
  const timesIn = pgInput('text', '08:30, 17:00', d.times);
  timesIn.oninput = () => { d.times = timesIn.value; };
  const timePick = pgInput('time', '', '08:30');
  const addTimeBtn = pgButton('+ Time', 'secondary small', () => {
    const v = timePick.value.trim();
    if (!v) return;
    const cur = String(d.times || '').split(',').map(t => t.trim()).filter(Boolean);
    if (!cur.includes(v)) cur.push(v);
    cur.sort();
    d.times = cur.join(', ');
    timesIn.value = d.times;
  });
  const timeRow = pgEl('div', 'pg-inline-row');
  timeRow.append(timesIn, timePick, addTimeBtn);
  weeklyBox.append(pgField('Days of week', dayRow), pgField('Run time(s) — HH:MM (comma-separated)', timeRow));

  const intField = pgField('Interval', intIn);
  const dailyField = pgField('Time', dailyTimeIn);
  const syncFreq = () => {
    d.frequency = freqSel.value;
    intField.hidden = d.frequency !== 'm' && d.frequency !== 'h';
    dailyField.hidden = d.frequency !== 'daily';
    weeklyBox.hidden = d.frequency !== 'weekly';
  };
  freqSel.onchange = syncFreq;
  syncFreq();

  const wfHead = pgEl('div', 'wf-head');
  const wfTitle = pgEl('div', 'pg-card-title', 'Visual Workflow');
  const wfBtns = pgEl('div', 'pg-actions');
  const wfList = pgEl('div', 'wf-list');
  const applyTemplate = tpl => {
    d.workflow = tpl.nodes.map(s => ({ ...s }));
    d.edges = tpl.edges.map(e => ({ ...e }));
    if (typeof wfcAutoLayout === 'function') wfcAutoLayout(d);
    d.selectedNodeId = null;
    drawWorkflow();
  };
  const modeToggle = pgButton(SCHED_PAGE.viewMode === 'canvas' ? 'List view' : 'Flow canvas', 'ghost small', () => {
    SCHED_PAGE.viewMode = SCHED_PAGE.viewMode === 'canvas' ? 'list' : 'canvas';
    pgButtonContent(modeToggle, SCHED_PAGE.viewMode === 'canvas' ? 'List view' : 'Flow canvas');
    drawWorkflow();
  });
  const drawWorkflow = () => {
    if (SCHED_PAGE.viewMode === 'canvas' && typeof wfcBuildCanvasWidget === 'function') {
      wfList.replaceChildren(wfcBuildCanvasWidget(d));
      return;
    }
    if (!d.workflow.length) {
      wfList.replaceChildren(pgEl('div', 'pg-hint', 'Load a branching SSO + Menu + Form template above or add nodes in Flow Canvas.'));
      return;
    }
    wfList.replaceChildren(...d.workflow.map((step, idx) => schedStepEditor(d, step, idx, drawWorkflow)));
  };
  wfBtns.append(
    pgButton('SSO + Menu + Form', 'secondary small', () => applyTemplate(SCHED_TPL_SSO)),
    pgButton('Simple Form', 'secondary small', () => applyTemplate(SCHED_TPL_FORM)),
    modeToggle,
    pgButton('Add step', 'primary small', () => {
      const id = typeof wfcNextNodeId === 'function' ? wfcNextNodeId(d) : ('n' + (d.workflow.length + 1));
      const prev = d.workflow[d.workflow.length - 1];
      d.workflow.push({ id, action: 'click', label: '', target: '', value: '', note: '' });
      if (prev && typeof wfcNextEdgeId === 'function') {
        d.edges.push({ id: wfcNextEdgeId(d), from: prev.id, to: id, branch: prev.action === 'condition' ? 'true' : 'next' });
      }
      if (typeof wfcAutoLayout === 'function') wfcAutoLayout(d);
      drawWorkflow();
    }, 'plus')
  );
  wfHead.append(wfTitle, wfBtns);
  drawWorkflow();

  const promptIn = autoTextarea('Optional extra instructions or fallback notes for the agent…');
  promptIn.value = d.prompt;
  promptIn.oninput = () => { d.prompt = promptIn.value; };

  const acts = pgEl('div', 'pg-actions');
  acts.append(
    pgButton(isEdit ? 'Save changes' : 'Save schedule', 'primary', () => {
      if (d.frequency === 'weekly' && (!d.days.length || !String(d.times || '').trim())) {
        return pgToast('Select at least one day and one time (HH:MM).', 'danger');
      }
      if (!d.prompt.trim() && !d.workflow.length) {
        return pgToast('Enter a prompt or add at least one workflow node.', 'danger');
      }
      const payload = {
        op: isEdit ? 'schedUpdate' : 'schedAdd',
        expr: schedBuildExpr(d),
        name: d.name.trim(),
        startUrl: d.startUrl.trim(),
        prompt: d.prompt.trim(),
        workflow: d.workflow,
        edges: d.edges || []
      };
      if (isEdit) payload.id = SCHED_PAGE.editingId;
      send(payload);
    }, 'check'),
    pgButton('Cancel', 'ghost', () => {
      if (window.__wfcCleanup) window.__wfcCleanup();
      SCHED_PAGE.formOpen = false;
      SCHED_PAGE.editingId = null;
      SCHED_PAGE.render();
    })
  );

  card.append(topGrid, pgField('Schedule frequency', freqSel), intField, dailyField, weeklyBox, wfHead, wfList, pgField('Extra prompt / notes', promptIn), acts);
  return card;
}

function schedStepEditor(d, step, idx, redraw) {
  const box = pgEl('div', 'wf-step');
  const top = pgEl('div', 'wf-step-top');
  const num = pgEl('span', 'pg-badge acc', '#' + (idx + 1));
  const actSel = pgEl('select', 'pg-input wf-act');
  SCHED_ACTIONS.forEach(a => actSel.append(Object.assign(pgEl('option', '', a.label), { value: a.value, selected: step.action === a.value })));
  const move = pgEl('div', 'wf-step-btns');
  const up = pgButton('↑', 'ghost small', () => {
    if (idx === 0) return;
    [d.workflow[idx - 1], d.workflow[idx]] = [d.workflow[idx], d.workflow[idx - 1]];
    redraw();
  });
  const down = pgButton('↓', 'ghost small', () => {
    if (idx >= d.workflow.length - 1) return;
    [d.workflow[idx + 1], d.workflow[idx]] = [d.workflow[idx], d.workflow[idx + 1]];
    redraw();
  });
  const del = pgIconButton('trash', 'Remove step', () => { d.workflow.splice(idx, 1); redraw(); }, 'danger');
  move.append(up, down, del);
  top.append(num, actSel, move);

  const meta = SCHED_ACTION_MAP[step.action] || SCHED_ACTIONS[2];
  const targetIn = pgInput('text', meta.t, step.target);
  const valIn = pgInput('text', meta.v, step.value);
  const noteIn = pgInput('text', 'Optional note / fallback instruction', step.note);
  targetIn.oninput = () => { step.target = targetIn.value; };
  valIn.oninput = () => { step.value = valIn.value; };
  noteIn.oninput = () => { step.note = noteIn.value; };
  actSel.onchange = () => {
    step.action = actSel.value;
    const m = SCHED_ACTION_MAP[step.action] || SCHED_ACTIONS[2];
    targetIn.placeholder = m.t;
    valIn.placeholder = m.v;
    if (step.action === 'sso_login' && !step.value) {
      step.value = 'reuse-session';
      valIn.value = 'reuse-session';
    }
  };
  const grid = pgEl('div', 'wf-step-grid');
  grid.append(targetIn, valIn);
  box.append(top, grid, noteIn);
  return box;
}

function schedMeta(job) {
  const parts = [schedDescribe(job.expr)];
  if (job.startUrl) parts.push(job.startUrl);
  if (job.enabled && job.nextRunAt) parts.push('next ' + autoWhen(job.nextRunAt, '-'));
  if (job.lastRunAt) parts.push('last ' + pgTime(job.lastRunAt));
  return parts.join(' · ');
}

function schedRow(job) {
  const steps = Array.isArray(job.workflow) ? job.workflow : [];
  const title = job.name || job.prompt || job.startUrl || job.id;
  const wrap = pgEl('div', 'sched-item-wrap');
  const actions = [
    pgButton('Run now', 'primary small', () => send({ op: 'schedRunNow', id: job.id }), 'play'),
    pgIconButton('edit', 'Edit schedule', () => SCHED_PAGE.startEdit(job)),
    pgButton(job.enabled ? 'Disable' : 'Enable', 'ghost small', () => send({ op: 'schedToggle', id: job.id, enabled: !job.enabled })),
    pgIconButton('trash', 'Delete schedule', () => pgConfirm('Delete this schedule?', 'This schedule will no longer run.', 'Delete', () => send({ op: 'schedRemove', id: job.id })), 'danger')
  ];
  const row = pgRow(title, schedMeta(job), actions, steps.length ? 'layers' : 'clock');
  const titleEl = row.querySelector('.pg-title');
  const edgesCount = Array.isArray(job.edges) ? job.edges.length : 0;
  if (steps.length) titleEl.after(pgBadge(steps.length + ' node' + (steps.length > 1 ? 's' : '') + (edgesCount ? ' · ' + edgesCount + ' links' : ''), 'info'));
  if (window.__wfLive?.jobId === job.id && window.__wfLive.running) titleEl.after(pgBadge('● Live', 'ok'));
  if (!job.enabled) titleEl.after(pgBadge('Disabled', 'warn'));
  wrap.append(row);

  if (steps.length) {
    const isOpen = SCHED_PAGE.expanded.has(job.id);
    const previewBtn = pgButton(isOpen ? 'Hide steps' : 'View steps (' + steps.length + ')', 'ghost small', () => {
      if (SCHED_PAGE.expanded.has(job.id)) SCHED_PAGE.expanded.delete(job.id);
      else SCHED_PAGE.expanded.add(job.id);
      SCHED_PAGE.render();
    });
    const listWrap = pgEl('div', 'wf-preview');
    listWrap.hidden = !isOpen;
    steps.forEach((s, i) => {
      const label = (SCHED_ACTION_MAP[s.action]?.label || s.action || 'Step');
      const text = [s.target, s.value, s.note].filter(Boolean).join(' · ');
      const line = pgEl('div', 'wf-preview-row');
      line.append(pgBadge('#' + (i + 1), 'acc'), pgBadge(label, 'info'), pgEl('span', 'pg-meta', text || '-'));
      listWrap.append(line);
    });
    wrap.append(previewBtn, listWrap);
  }
  return wrap;
}

pgRegister(SCHED_PAGE);
pgListen('schedules', payload => {
  autoReport(payload);
  if (payload && Array.isArray(payload.jobs)) SCHED_PAGE.jobs = payload.jobs;
  if (payload && payload.ok && !payload.ranId) {
    if (window.__wfcCleanup) window.__wfcCleanup();
    SCHED_PAGE.formOpen = false;
    SCHED_PAGE.editingId = null;
  }
  if (payload && payload.ranId) {
    const ranJob = SCHED_PAGE.jobs.find(j => j.id === payload.ranId);
    if (payload.ranHasWorkflow && ranJob) {
      if (window.__wfLive) window.__wfLive.reset(ranJob.id, ranJob.workflow || []);
      pgToast('Live workflow running — watch nodes highlight.', 'ok');
      SCHED_PAGE.startEdit(ranJob);
      return;
    }
    pgToast('Workflow launched in Agent.', 'ok');
    window.plPane('agent');
  }
  SCHED_PAGE.render();
});
