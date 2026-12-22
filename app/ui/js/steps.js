const MIN_SHOWN_ELAPSED_SEC = 1;

const STEP_ICONS = {
  edit: '<svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round"><path d="M9 4v16M15 4v16"/><circle cx="9" cy="9" r="2"/><circle cx="15" cy="15" r="2"/></svg>',
  think: '<svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round"><path d="M12 3a6 6 0 0 0-4.2 10.2c.7.7 1.2 1.7 1.2 2.8h6c0-1.1.5-2.1 1.2-2.8A6 6 0 0 0 12 3Z"/><path d="M9.5 19h5M10.5 22h3"/></svg>',
  term: '<svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round"><rect x="3" y="4" width="18" height="16" rx="2.5"/><path d="m7 10 3 2.5L7 15M12.5 15h4.5"/></svg>',
  browser: '<svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round"><path d="M14 4h6v6M20 4l-8 8"/><path d="M18 13v5a2 2 0 0 1-2 2H6a2 2 0 0 1-2-2V8a2 2 0 0 1 2-2h5"/></svg>',
  globe: '<svg width="11" height="11" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><circle cx="12" cy="12" r="9"/><path d="M3 12h18M12 3a13 13 0 0 1 0 18M12 3a13 13 0 0 0 0 18"/></svg>',
  search: '<svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round"><circle cx="11" cy="11" r="6.5"/><path d="m20 20-3.8-3.8"/></svg>',
  plug: '<svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round"><path d="M12 22v-5M9 8V2M15 8V2M6 8h12v4a6 6 0 0 1-12 0V8Z"/></svg>',
  note: '<svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round"><path d="M14 3H6a2 2 0 0 0-2 2v14a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V9z"/><path d="M14 3v6h6M8 13h8M8 17h5"/></svg>',
  ok: '<svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><circle cx="12" cy="12" r="9"/><path d="m8.5 12.2 2.4 2.4 4.8-5"/></svg>',
  warn: '<svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round"><path d="M12 3 2.8 19.5A1 1 0 0 0 3.7 21h16.6a1 1 0 0 0 .9-1.5L12 3Z"/><path d="M12 9.5v4.5M12 17h.01"/></svg>',
  err: '<svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round"><circle cx="12" cy="12" r="9"/><path d="m15 9-6 6M9 9l6 6"/></svg>',
  chev: '<svg width="12" height="12" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="m6 9 6 6 6-6"/></svg>'
};

function buildStepRow(rawLine, elapsedSec) {
  const p = parseAgentStepLine(rawLine);
  const row = document.createElement('div');
  row.className = 'sline k-' + p.kind;
  const ico = document.createElement('span');
  ico.className = 'sico';
  ico.innerHTML = STEP_ICONS[p.icon] || STEP_ICONS.term;
  row.appendChild(ico);

  const main = document.createElement('div');
  main.className = 'smain';
  if (p.verb) {
    const v = document.createElement('span');
    v.className = 'sverb';
    v.textContent = p.verb;
    main.appendChild(v);
  }
  if (p.badge) {
    const b = document.createElement('span');
    b.className = 'sbadge';
    b.innerHTML = STEP_ICONS.globe + '<span>' + p.badge + '</span>';
    main.appendChild(b);
  }
  if (p.desc) {
    const d = document.createElement('span');
    d.className = 'sdesc';
    d.textContent = p.desc;
    main.appendChild(d);
  }
  if (p.pill) {
    const code = document.createElement('span');
    code.className = 'spill';
    code.textContent = p.pill;
    code.title = p.raw || p.pill;
    main.appendChild(code);
  }
  if (p.diffAdd) {
    const a = document.createElement('span');
    a.className = 'sdiff-add';
    a.textContent = p.diffAdd;
    main.appendChild(a);
  }
  if (p.diffDel) {
    const dl = document.createElement('span');
    dl.className = 'sdiff-del';
    dl.textContent = p.diffDel;
    main.appendChild(dl);
  }
  if (typeof elapsedSec === 'number' && elapsedSec >= MIN_SHOWN_ELAPSED_SEC) {
    const dur = document.createElement('span');
    dur.className = 'sdur';
    dur.textContent = '- ' + elapsedSec + 's';
    main.appendChild(dur);
  }
  if (p.raw) {
    const btn = document.createElement('button');
    btn.type = 'button';
    btn.className = 'sexp';
    btn.title = 'Toggle full details';
    btn.innerHTML = STEP_ICONS.chev;
    btn.onclick = () => row.classList.toggle('expanded');
    main.appendChild(btn);
    const pre = document.createElement('pre');
    pre.className = 'sraw';
    pre.textContent = p.raw;
    main.appendChild(pre);
  }
  row.appendChild(main);
  return row;
}

const STEP_TOGGLE_LABELS = { open: 'Hide', closed: 'Show' };
const STEP_TOGGLE_TITLES = { open: 'Hide steps', closed: 'Show steps' };
const USER_TOGGLED_FLAG = '1';
const SCROLL_STEP_BODY_TO_END = 99999;

function setStepOpen(wrap, open, fromUser) {
  if (!wrap) return;
  const state = open ? 'open' : 'closed';
  wrap.classList.toggle('open', open);
  if (fromUser) wrap.dataset.userToggled = USER_TOGGLED_FLAG;
  const head = wrap.querySelector('.stephead');
  if (head) head.setAttribute('aria-expanded', String(open));
  const btn = wrap.querySelector('.step-toggle');
  if (!btn) return;
  btn.textContent = STEP_TOGGLE_LABELS[state];
  btn.title = STEP_TOGGLE_TITLES[state];
}

function stepUserToggled(wrap) {
  return wrap.dataset.userToggled === USER_TOGGLED_FLAG;
}

function collapseStepUnlessUserToggled(wrap) {
  if (wrap && !stepUserToggled(wrap)) setStepOpen(wrap, false, false);
}

function collapseFinishedStep(wrap, label) {
  if (!wrap) return;
  const live = wrap.querySelector('.sline.live');
  if (live) live.remove();
  if (label) wrap.querySelector('.stxt').textContent = label;
  wrap.classList.add('done');
  wrap.querySelector('.stepbody').scrollTop = SCROLL_STEP_BODY_TO_END;
  collapseStepUnlessUserToggled(wrap);
}

function beginStepGroup() {
  hideWelcome();
  noteRunStep();
  addLiveSegment();
  const chat = document.getElementById('chat');
  const wrap = document.createElement('div');
  wrap.className = 'step open';
  wrap.dataset.lastTs = String(Date.now());
  wrap.innerHTML =
    '<div class="stephead" role="button" aria-expanded="true"><span class="caret">▸</span><span class="stxt">Working…</span>' +
    '<span class="scount">0 steps</span><button type="button" class="step-toggle"></button></div><div class="stepbody"></div>';
  const toggle = e => {
    e.stopPropagation();
    setStepOpen(wrap, !wrap.classList.contains('open'), true);
  };
  wrap.querySelector('.stephead').onclick = toggle;
  wrap.querySelector('.step-toggle').onclick = toggle;
  setStepOpen(wrap, true, false);
  chat.appendChild(wrap);
  chat.scrollTop = chat.scrollHeight;
  return wrap;
}
