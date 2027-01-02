const WFC_NODE_W = 196;
const WFC_NODE_H = 68;
const WFC_TRIG_ID = '__trigger__';
const WFC_TRIG_X = 36;
const WFC_TRIG_Y = 128;

const WFC_META = {
  open_url: { icon: 'globe', color: '#4d9de0', short: 'Open URL' },
  sso_login: { icon: 'lock', color: '#e8a855', short: 'SSO Login' },
  condition: { icon: 'sliders', color: '#34c795', short: 'IF / Else' },
  pause_user: { icon: 'shield', color: '#e06c75', short: 'Pause / OTP' },
  click: { icon: 'target', color: '#7c8cf8', short: 'Click' },
  fill: { icon: 'edit', color: '#38bdf8', short: 'Fill Field' },
  select: { icon: 'layers', color: '#22d3ee', short: 'Select' },
  wait: { icon: 'clock', color: '#94a3b8', short: 'Wait' },
  press: { icon: 'terminal', color: '#a1a1aa', short: 'Press Key' },
  assert_text: { icon: 'check', color: '#34d399', short: 'Verify' },
  notify: { icon: 'send', color: '#b48eff', short: 'Notify' },
  prompt: { icon: 'zap', color: '#cbd5e1', short: 'Agent Step' }
};

const WFC_BRANCH_COLOR = {
  next: '#8b95a7',
  true: '#34c795',
  false: '#e8a855',
  error: '#e06c75'
};

function wfcEnsureGraph(d) {
  const used = new Set();
  d.workflow.forEach((s, i) => {
    if (!s.id || used.has(s.id)) {
      let n = i + 1;
      while (used.has('n' + n)) n += 1;
      s.id = 'n' + n;
    }
    used.add(s.id);
    if (s.label == null) s.label = '';
  });
  if (!Array.isArray(d.edges)) d.edges = [];
  d.edges = d.edges.filter(e => used.has(e.from) && used.has(e.to) && e.from !== e.to);
  if (!d.edges.length && d.workflow.length > 1) {
    for (let i = 0; i < d.workflow.length - 1; i++) {
      d.edges.push({ id: 'e' + (i + 1), from: d.workflow[i].id, to: d.workflow[i + 1].id, branch: 'next' });
    }
  }
  const needsLayout = d.workflow.some(s => typeof s.x !== 'number' || typeof s.y !== 'number');
  if (needsLayout) wfcAutoLayout(d);
}

function wfcAutoLayout(d) {
  if (!d.workflow.length) return;
  const byId = new Map(d.workflow.map(s => [s.id, s]));
  const indeg = new Map(d.workflow.map(s => [s.id, 0]));
  const adj = new Map(d.workflow.map(s => [s.id, []]));
  d.edges.forEach(e => {
    if (indeg.has(e.to) && adj.has(e.from)) {
      indeg.set(e.to, indeg.get(e.to) + 1);
      adj.get(e.from).push(e.to);
    }
  });
  const level = new Map();
  const q = [];
  d.workflow.forEach(s => {
    if (indeg.get(s.id) === 0) {
      level.set(s.id, 0);
      q.push(s.id);
    }
  });
  if (!q.length) {
    level.set(d.workflow[0].id, 0);
    q.push(d.workflow[0].id);
  }
  while (q.length) {
    const id = q.shift();
    const lv = level.get(id) || 0;
    (adj.get(id) || []).forEach(nxt => {
      if (!level.has(nxt) || level.get(nxt) < lv + 1) {
        if (lv + 1 <= d.workflow.length) {
          level.set(nxt, lv + 1);
          q.push(nxt);
        }
      }
    });
  }
  const cols = new Map();
  d.workflow.forEach((s, i) => {
    const lv = level.has(s.id) ? level.get(s.id) : i;
    if (!cols.has(lv)) cols.set(lv, []);
    cols.get(lv).push(s);
  });
  const colKeys = [...cols.keys()].sort((a, b) => a - b);
  colKeys.forEach((lv, ci) => {
    const list = cols.get(lv);
    const totalH = list.length * WFC_NODE_H + Math.max(0, list.length - 1) * 46;
    const startY = Math.max(36, WFC_TRIG_Y + WFC_NODE_H / 2 - totalH / 2);
    list.forEach((s, ri) => {
      s.x = 286 + ci * 256;
      s.y = Math.round(startY + ri * (WFC_NODE_H + 46));
    });
  });
  byId.forEach(() => {});
}

function wfcNextNodeId(d) {
  let n = d.workflow.length + 1;
  while (d.workflow.some(s => s.id === 'n' + n)) n += 1;
  return 'n' + n;
}

function wfcNextEdgeId(d) {
  let n = d.edges.length + 1;
  while (d.edges.some(e => e.id === 'e' + n)) n += 1;
  return 'e' + n;
}

function wfcStartNodes(d) {
  const hasIn = new Set(d.edges.map(e => e.to));
  const roots = d.workflow.filter(s => !hasIn.has(s.id));
  if (roots.length) return roots;
  return d.workflow.length ? [d.workflow[0]] : [];
}

function wfcBezier(x1, y1, x2, y2) {
  const dx = Math.max(54, Math.abs(x2 - x1) * 0.5);
  return 'M ' + x1 + ' ' + y1 + ' C ' + (x1 + dx) + ' ' + y1 + ', ' + (x2 - dx) + ' ' + y2 + ', ' + x2 + ' ' + y2;
}

function wfcPortPoint(node, branch, isIn) {
  if (isIn) return { x: node.x, y: node.y + WFC_NODE_H / 2 };
  if (branch === 'true') return { x: node.x + WFC_NODE_W, y: node.y + WFC_NODE_H * 0.3 };
  if (branch === 'false') return { x: node.x + WFC_NODE_W, y: node.y + WFC_NODE_H * 0.72 };
  return { x: node.x + WFC_NODE_W, y: node.y + WFC_NODE_H / 2 };
}

function wfcBuildCanvasWidget(d, onGraphChange) {
  wfcEnsureGraph(d);
  const state = {
    selectedId: d.selectedNodeId || null,
    zoom: Number(d.canvasZoom) || 1,
    panX: Number(d.canvasPanX) || 0,
    panY: Number(d.canvasPanY) || 0,
    connecting: null,
    drag: null
  };

  const root = pgEl('div', 'wfc-shell');
  const toolbar = pgEl('div', 'wfc-toolbar');
  const layout = pgEl('div', 'wfc-layout');
  const stage = pgEl('div', 'wfc-stage');
  const world = pgEl('div', 'wfc-world');
  const svgNS = 'http://www.w3.org/2000/svg';
  const svg = document.createElementNS(svgNS, 'svg');
  svg.classList.add('wfc-edges');
  svg.setAttribute('width', '2600');
  svg.setAttribute('height', '1400');

  const defs = document.createElementNS(svgNS, 'defs');
  Object.entries(WFC_BRANCH_COLOR).forEach(([br, color]) => {
    const marker = document.createElementNS(svgNS, 'marker');
    marker.setAttribute('id', 'wfc-arr-' + br);
    marker.setAttribute('viewBox', '0 0 10 10');
    marker.setAttribute('refX', '9');
    marker.setAttribute('refY', '5');
    marker.setAttribute('markerWidth', '6');
    marker.setAttribute('markerHeight', '6');
    marker.setAttribute('orient', 'auto-start-reverse');
    const path = document.createElementNS(svgNS, 'path');
    path.setAttribute('d', 'M 0 1 L 10 5 L 0 9 z');
    path.setAttribute('fill', color);
    marker.append(path);
    defs.append(marker);
  });
  svg.append(defs);
  const edgesLayer = document.createElementNS(svgNS, 'g');
  const tempPath = document.createElementNS(svgNS, 'path');
  tempPath.classList.add('wfc-edge-temp');
  svg.append(edgesLayer, tempPath);

  const nodesLayer = pgEl('div', 'wfc-nodes');
  world.append(svg, nodesLayer);
  stage.append(world);

  const inspector = pgEl('aside', 'wfc-inspector');
  layout.append(stage, inspector);

  const zoomLbl = pgEl('span', 'wfc-zoom-lbl', Math.round(state.zoom * 100) + '%');
  const applyTransform = () => {
    d.canvasZoom = state.zoom;
    d.canvasPanX = state.panX;
    d.canvasPanY = state.panY;
    world.style.transform = 'translate(' + state.panX + 'px,' + state.panY + 'px) scale(' + state.zoom + ')';
    zoomLbl.textContent = Math.round(state.zoom * 100) + '%';
  };

  const toWorld = (clientX, clientY) => {
    const r = stage.getBoundingClientRect();
    return { x: (clientX - r.left - state.panX) / state.zoom, y: (clientY - r.top - state.panY) / state.zoom };
  };

  const liveForThis = () => {
    const live = window.__wfLive;
    if (!live || !d.jobId || live.jobId !== d.jobId) return null;
    return live;
  };
  const liveGlyph = st => ({ running: '●', done: '✓', paused: '⏸', failed: '✕' }[st] || '');

  const drawEdges = () => {
    edgesLayer.replaceChildren();
    const live = liveForThis();
    const byId = new Map(d.workflow.map(s => [s.id, s]));
    const trig = { id: WFC_TRIG_ID, x: WFC_TRIG_X, y: WFC_TRIG_Y };
    wfcStartNodes(d).forEach(st => {
      const a = wfcPortPoint(trig, 'next', false);
      const b = wfcPortPoint(st, 'next', true);
      const stLive = live?.nodes?.[st.id]?.status || '';
      const p = document.createElementNS(svgNS, 'path');
      p.setAttribute('d', wfcBezier(a.x, a.y, b.x, b.y));
      p.setAttribute('class', 'wfc-edge br-next wfc-edge-trig' + (stLive ? ' live-' + stLive : ''));
      p.setAttribute('marker-end', 'url(#wfc-arr-next)');
      edgesLayer.append(p);
    });
    d.edges.forEach(edge => {
      const from = byId.get(edge.from);
      const to = byId.get(edge.to);
      if (!from || !to) return;
      const br = edge.branch || 'next';
      const fromSt = live?.nodes?.[edge.from]?.status || '';
      const toSt = live?.nodes?.[edge.to]?.status || '';
      const liveCls = toSt === 'running' ? ' live-running' : (fromSt === 'done' && (toSt === 'done' || toSt === 'running') ? ' live-done' : (toSt === 'paused' ? ' live-paused' : (toSt === 'failed' ? ' live-failed' : '')));
      const a = wfcPortPoint(from, br, false);
      const b = wfcPortPoint(to, 'next', true);
      const dStr = wfcBezier(a.x, a.y, b.x, b.y);
      const g = document.createElementNS(svgNS, 'g');
      g.classList.add('wfc-edge-g');
      const hit = document.createElementNS(svgNS, 'path');
      hit.setAttribute('d', dStr);
      hit.setAttribute('class', 'wfc-edge-hit');
      const line = document.createElementNS(svgNS, 'path');
      line.setAttribute('d', dStr);
      line.setAttribute('class', 'wfc-edge br-' + br + liveCls);
      line.setAttribute('marker-end', 'url(#wfc-arr-' + br + ')');
      const title = document.createElementNS(svgNS, 'title');
      title.textContent = 'Click to remove connection (' + br + ')';
      g.append(title, hit, line);
      if (br === 'true' || br === 'false' || br === 'error') {
        const tx = document.createElementNS(svgNS, 'text');
        tx.setAttribute('x', String((a.x + b.x) / 2));
        tx.setAttribute('y', String((a.y + b.y) / 2 - 6));
        tx.setAttribute('class', 'wfc-edge-lbl br-' + br);
        tx.textContent = br === 'true' ? 'YES' : (br === 'false' ? 'NO' : 'ERR');
        g.append(tx);
      }
      g.onclick = ev => {
        ev.stopPropagation();
        d.edges = d.edges.filter(x => x.id !== edge.id);
        drawEdges();
        drawInspector();
      };
      edgesLayer.append(g);
    });
  };

  const drawInspector = () => {
    const sel = d.workflow.find(s => s.id === state.selectedId);
    d.selectedNodeId = state.selectedId;
    if (!sel) {
      inspector.replaceChildren(
        pgEl('div', 'wfc-ins-empty', 'Click a process node to edit its action, target, value, or branch links.'),
        pgEl('div', 'pg-hint', 'Tip: drag from a right dot (•) to another node\'s left dot to connect arrows. Click any arrow to delete it.')
      );
      return;
    }
    const meta = SCHED_ACTION_MAP[sel.action] || SCHED_ACTIONS[0];
    const head = pgEl('div', 'wfc-ins-head');
    head.append(pgEl('b', '', 'Node ' + sel.id.toUpperCase()), pgIconButton('trash', 'Delete node', () => {
      d.workflow = d.workflow.filter(s => s.id !== sel.id);
      d.edges = d.edges.filter(e => e.from !== sel.id && e.to !== sel.id);
      state.selectedId = null;
      redrawAll();
    }, 'danger'));

    const actSel = pgEl('select', 'pg-input');
    SCHED_ACTIONS.forEach(a => actSel.append(Object.assign(pgEl('option', '', a.label), { value: a.value, selected: sel.action === a.value })));
    const lblIn = pgInput('text', 'Short box title', sel.label || '');
    const tgtIn = pgInput('text', meta.t, sel.target || '');
    const valIn = pgInput('text', meta.v, sel.value || '');
    const noteIn = pgEl('textarea', 'pg-input wfc-note', '');
    noteIn.value = sel.note || '';
    noteIn.placeholder = 'Optional condition / fallback note…';

    lblIn.oninput = () => { sel.label = lblIn.value; drawNodes(); };
    tgtIn.oninput = () => { sel.target = tgtIn.value; drawNodes(); };
    valIn.oninput = () => { sel.value = valIn.value; };
    noteIn.oninput = () => { sel.note = noteIn.value; };
    actSel.onchange = () => {
      sel.action = actSel.value;
      const m = SCHED_ACTION_MAP[sel.action] || SCHED_ACTIONS[0];
      tgtIn.placeholder = m.t;
      valIn.placeholder = m.v;
      if (sel.action === 'sso_login' && !sel.value) {
        sel.value = 'reuse-session';
        valIn.value = 'reuse-session';
      }
      if (sel.action === 'condition') {
        d.edges = d.edges.map(e => (e.from === sel.id && e.branch === 'next') ? { ...e, branch: 'true' } : e);
      } else {
        d.edges = d.edges.map(e => (e.from === sel.id && (e.branch === 'true' || e.branch === 'false')) ? { ...e, branch: 'next' } : e);
      }
      redrawAll();
    };

    const linkBox = pgEl('div', 'wfc-ins-links');
    linkBox.append(pgEl('span', 'mot-rail-lbl', 'Outgoing arrows'));
    const branches = sel.action === 'condition' ? ['true', 'false'] : ['next'];
    branches.forEach(br => {
      const existing = d.edges.find(e => e.from === sel.id && e.branch === br);
      const selTo = pgEl('select', 'pg-input');
      selTo.append(Object.assign(pgEl('option', '', '— none —'), { value: '' }));
      d.workflow.filter(o => o.id !== sel.id).forEach(o => {
        const oTitle = o.label || (WFC_META[o.action]?.short || o.action);
        selTo.append(Object.assign(pgEl('option', '', o.id.toUpperCase() + ': ' + oTitle), { value: o.id, selected: existing?.to === o.id }));
      });
      selTo.onchange = () => {
        d.edges = d.edges.filter(e => !(e.from === sel.id && e.branch === br));
        if (selTo.value) d.edges.push({ id: wfcNextEdgeId(d), from: sel.id, to: selTo.value, branch: br });
        drawEdges();
      };
      const lbl = br === 'true' ? 'If YES (true) →' : (br === 'false' ? 'If NO (false) →' : 'Next →');
      linkBox.append(pgField(lbl, selTo));
    });

    const dupBtn = pgButton('Duplicate node', 'secondary small', () => {
      const id = wfcNextNodeId(d);
      const copy = { ...sel, id, x: (sel.x || 300) + 34, y: (sel.y || 140) + 46 };
      d.workflow.push(copy);
      state.selectedId = id;
      redrawAll();
    }, 'plus');

    inspector.replaceChildren(
      head,
      pgField('Action', actSel),
      pgField('Label', lblIn),
      pgField(sel.action === 'condition' ? 'Condition check' : 'Target', tgtIn),
      pgField(sel.action === 'sso_login' ? 'Session hint (no passwords!)' : 'Value', valIn),
      pgField('Notes', noteIn),
      linkBox,
      dupBtn
    );
  };

  const drawNodes = () => {
    nodesLayer.replaceChildren();
    const trig = pgEl('div', 'wfc-node wfc-trigger');
    trig.style.left = WFC_TRIG_X + 'px';
    trig.style.top = WFC_TRIG_Y + 'px';
    const trigIco = pgEl('span', 'wfc-node-ico');
    trigIco.innerHTML = uiIcon('calendar', 14);
    const trigTxt = pgEl('div', 'wfc-node-txt');
    trigTxt.append(pgEl('b', '', 'Schedule Trigger'), pgEl('span', '', schedDescribe(schedBuildExpr(d))));
    const trigOut = pgEl('button', 'wfc-port out br-next');
    trigOut.type = 'button';
    trigOut.title = 'Drag to any node to set it as the start node';
    trigOut.onpointerdown = ev => {
      ev.stopPropagation();
      ev.preventDefault();
      const a = wfcPortPoint({ id: WFC_TRIG_ID, x: WFC_TRIG_X, y: WFC_TRIG_Y }, 'next', false);
      state.connecting = { from: WFC_TRIG_ID, branch: 'next', ax: a.x, ay: a.y };
      tempPath.setAttribute('d', wfcBezier(a.x, a.y, a.x + 24, a.y));
      tempPath.style.stroke = WFC_BRANCH_COLOR.next;
      tempPath.style.display = 'block';
    };
    trig.append(trigIco, trigTxt, trigOut);
    nodesLayer.append(trig);

    const live = liveForThis();
    d.workflow.forEach(s => {
      const m = WFC_META[s.action] || WFC_META.prompt;
      const stObj = live?.nodes?.[s.id];
      const stCls = stObj?.status ? (' st-' + stObj.status) : '';
      const el = pgEl('div', 'wfc-node' + (state.selectedId === s.id ? ' sel' : '') + stCls);
      el.dataset.nodeId = s.id;
      el.style.left = (s.x || 300) + 'px';
      el.style.top = (s.y || 120) + 'px';
      el.style.setProperty('--node-c', m.color);
      if (stObj?.note) el.title = stObj.status.toUpperCase() + ': ' + stObj.note;

      const inPort = pgEl('button', 'wfc-port in');
      inPort.type = 'button';
      inPort.dataset.portIn = s.id;
      inPort.title = 'Input port';

      const ico = pgEl('span', 'wfc-node-ico');
      ico.innerHTML = uiIcon(m.icon, 14);
      const txt = pgEl('div', 'wfc-node-txt');
      const title = s.label || m.short;
      const sub = stObj?.note || s.target || s.value || s.note || m.short;
      txt.append(pgEl('b', '', title), pgEl('span', '', sub));

      el.append(inPort, ico, txt);
      if (stObj?.status) {
        const badge = pgEl('span', 'wfc-st-badge ' + stObj.status, liveGlyph(stObj.status));
        el.append(badge);
      }

      const outBranches = s.action === 'condition' ? ['true', 'false'] : ['next'];
      outBranches.forEach(br => {
        const port = pgEl('button', 'wfc-port out br-' + br);
        port.type = 'button';
        port.title = br === 'true' ? 'Drag to connect YES branch' : (br === 'false' ? 'Drag to connect NO branch' : 'Drag to connect arrow');
        if (br === 'true') port.textContent = 'Y';
        if (br === 'false') port.textContent = 'N';
        port.onpointerdown = ev => {
          ev.stopPropagation();
          ev.preventDefault();
          const a = wfcPortPoint(s, br, false);
          state.connecting = { from: s.id, branch: br, ax: a.x, ay: a.y };
          tempPath.setAttribute('d', wfcBezier(a.x, a.y, a.x + 20, a.y));
          tempPath.style.stroke = WFC_BRANCH_COLOR[br];
          tempPath.style.display = 'block';
        };
        el.append(port);
      });

      el.onpointerdown = ev => {
        if (ev.target.closest('.wfc-port')) return;
        ev.stopPropagation();
        state.selectedId = s.id;
        const p0 = toWorld(ev.clientX, ev.clientY);
        state.drag = { type: 'node', node: s, el, offX: p0.x - (s.x || 0), offY: p0.y - (s.y || 0) };
        nodesLayer.querySelectorAll('.wfc-node.sel').forEach(n => n.classList.remove('sel'));
        el.classList.add('sel');
        drawInspector();
      };
      nodesLayer.append(el);
    });
  };

  const liveBar = pgEl('div', 'wfc-live-bar');
  const liveLogs = pgEl('div', 'wfc-live-logs');
  liveLogs.hidden = true;
  let logsOpen = false;
  const drawLiveBar = () => {
    const live = liveForThis();
    if (!live) {
      liveBar.hidden = true;
      liveLogs.hidden = true;
      return;
    }
    liveBar.hidden = false;
    const total = d.workflow.length;
    const doneCount = Object.values(live.nodes).filter(n => n.status === 'done').length;
    const hasFail = Object.values(live.nodes).some(n => n.status === 'failed');
    const hasPause = Object.values(live.nodes).some(n => n.status === 'paused');
    const phase = live.running ? 'running' : (hasFail ? 'failed' : (hasPause ? 'paused' : 'done'));
    const label = live.running ? 'Running live' : (hasFail ? 'Finished with error' : (hasPause ? 'Paused — needs your input' : 'Completed'));
    const left = pgEl('div', 'wfc-live-left');
    left.append(
      pgEl('span', 'wfc-live-dot ' + phase),
      pgEl('b', '', label),
      pgEl('span', 'mot-mono-pill', doneCount + '/' + total + ' done · ' + live.elapsedText())
    );
    const right = pgEl('div', 'pg-actions');
    const logBtn = pgButton(logsOpen ? 'Hide log' : 'Live log (' + live.logs.length + ')', 'ghost small', () => {
      logsOpen = !logsOpen;
      drawLiveBar();
    });
    const chatBtn = pgButton('Open Agent Chat', 'secondary small', () => window.plPane('agent'), 'chat');
    const resetBtn = pgButton('Reset', 'ghost small', () => { live.clear(); drawNodes(); drawEdges(); drawLiveBar(); });
    right.append(logBtn, chatBtn, resetBtn);
    liveBar.replaceChildren(left, right);
    liveLogs.hidden = !logsOpen || !live.logs.length;
    if (!liveLogs.hidden) {
      liveLogs.replaceChildren(...live.logs.slice(-6).map(item => {
        const line = pgEl('div', 'wfc-live-line');
        line.append(pgEl('span', 'wfc-live-ts', item.time), pgEl('span', '', item.text));
        return line;
      }));
    }
  };
  const unsubLive = window.__wfLive ? window.__wfLive.subscribe(() => {
    if (!document.body.contains(root)) {
      if (unsubLive) unsubLive();
      return;
    }
    if (!state.drag && !state.connecting) drawNodes();
    drawEdges();
    drawLiveBar();
  }) : null;

  const redrawAll = () => {
    drawNodes();
    drawEdges();
    drawInspector();
    drawLiveBar();
    if (onGraphChange) onGraphChange();
  };

  stage.onpointerdown = ev => {
    if (ev.target !== stage && ev.target !== world && ev.target !== svg) return;
    state.selectedId = null;
    state.drag = { type: 'pan', sx: ev.clientX, sy: ev.clientY, px: state.panX, py: state.panY };
    nodesLayer.querySelectorAll('.wfc-node.sel').forEach(n => n.classList.remove('sel'));
    drawInspector();
  };

  if (window.__wfcCleanup) window.__wfcCleanup();
  const onMove = ev => {
    if (state.drag) {
      if (state.drag.type === 'pan') {
        state.panX = state.drag.px + (ev.clientX - state.drag.sx);
        state.panY = state.drag.py + (ev.clientY - state.drag.sy);
        applyTransform();
      } else if (state.drag.type === 'node') {
        const pt = toWorld(ev.clientX, ev.clientY);
        const nx = Math.max(16, Math.round((pt.x - state.drag.offX) / 8) * 8);
        const ny = Math.max(16, Math.round((pt.y - state.drag.offY) / 8) * 8);
        state.drag.node.x = nx;
        state.drag.node.y = ny;
        state.drag.el.style.left = nx + 'px';
        state.drag.el.style.top = ny + 'px';
        drawEdges();
      }
    } else if (state.connecting) {
      const pt = toWorld(ev.clientX, ev.clientY);
      tempPath.setAttribute('d', wfcBezier(state.connecting.ax, state.connecting.ay, pt.x, pt.y));
    }
  };
  const onUp = ev => {
    if (state.connecting) {
      const targetEl = document.elementFromPoint(ev.clientX, ev.clientY)?.closest('.wfc-node');
      const toId = targetEl?.dataset?.nodeId;
      if (toId && toId !== state.connecting.from) {
        const { from, branch } = state.connecting;
        if (from === WFC_TRIG_ID) {
          const idx = d.workflow.findIndex(s => s.id === toId);
          if (idx >= 0) {
            const [picked] = d.workflow.splice(idx, 1);
            d.workflow.unshift(picked);
            d.edges = d.edges.filter(e => e.to !== toId);
            pgToast('Start node set to ' + (picked.label || picked.id.toUpperCase()), 'ok');
          }
        } else {
          d.edges = d.edges.filter(e => !(e.from === from && e.branch === branch));
          d.edges.push({ id: wfcNextEdgeId(d), from, to: toId, branch });
        }
        drawEdges();
        drawInspector();
      }
      state.connecting = null;
      tempPath.style.display = 'none';
    }
    state.drag = null;
  };
  window.addEventListener('pointermove', onMove);
  window.addEventListener('pointerup', onUp);
  window.__wfcCleanup = () => {
    window.removeEventListener('pointermove', onMove);
    window.removeEventListener('pointerup', onUp);
    if (unsubLive) unsubLive();
  };

  stage.onwheel = ev => {
    if (!ev.ctrlKey && !ev.metaKey) return;
    ev.preventDefault();
    state.zoom = Math.max(0.55, Math.min(1.5, Number((state.zoom + (ev.deltaY < 0 ? 0.08 : -0.08)).toFixed(2))));
    applyTransform();
  };

  const fitView = () => {
    const sw = stage.clientWidth || 720;
    const sh = stage.clientHeight || 380;
    let maxX = WFC_TRIG_X + WFC_NODE_W;
    let maxY = WFC_TRIG_Y + WFC_NODE_H;
    d.workflow.forEach(s => {
      maxX = Math.max(maxX, (s.x || 0) + WFC_NODE_W + 40);
      maxY = Math.max(maxY, (s.y || 0) + WFC_NODE_H + 40);
    });
    const z = Math.min(1, Math.max(0.55, Math.min(sw / maxX, sh / maxY)));
    state.zoom = Number(z.toFixed(2));
    state.panX = 12;
    state.panY = 16;
    applyTransform();
  };

  const addSel = pgEl('select', 'pg-input wfc-add-sel');
  addSel.append(Object.assign(pgEl('option', '', '+ Add node…'), { value: '' }));
  SCHED_ACTIONS.forEach(a => addSel.append(Object.assign(pgEl('option', '', a.label), { value: a.value })));
  addSel.onchange = () => {
    const action = addSel.value;
    if (!action) return;
    addSel.value = '';
    const id = wfcNextNodeId(d);
    const prev = d.workflow.find(s => s.id === state.selectedId) || d.workflow[d.workflow.length - 1];
    const x = prev ? (prev.x || 280) + 250 : 286;
    const y = prev ? (prev.y || 128) : WFC_TRIG_Y;
    const m = WFC_META[action] || WFC_META.prompt;
    d.workflow.push({ id, action, label: m.short, target: '', value: action === 'sso_login' ? 'reuse-session' : '', note: '', x, y });
    if (prev) {
      const br = prev.action === 'condition'
        ? (d.edges.some(e => e.from === prev.id && e.branch === 'true') ? 'false' : 'true')
        : 'next';
      if (!d.edges.some(e => e.from === prev.id && e.branch === br)) {
        d.edges.push({ id: wfcNextEdgeId(d), from: prev.id, to: id, branch: br });
      }
    }
    state.selectedId = id;
    redrawAll();
  };

  const liveRunBtn = d.jobId ? pgButton('Live Run', 'primary small', () => send({ op: 'schedRunNow', id: d.jobId }), 'play') : null;
  if (liveRunBtn) toolbar.append(liveRunBtn);
  toolbar.append(
    addSel,
    pgButton('Auto Layout', 'secondary small', () => { wfcAutoLayout(d); redrawAll(); fitView(); }, 'layers'),
    pgButton('−', 'ghost small', () => { state.zoom = Math.max(0.55, Number((state.zoom - 0.1).toFixed(2))); applyTransform(); }),
    zoomLbl,
    pgButton('+', 'ghost small', () => { state.zoom = Math.min(1.5, Number((state.zoom + 0.1).toFixed(2))); applyTransform(); }),
    pgButton('Fit', 'ghost small', fitView)
  );

  root.append(toolbar, layout, liveBar, liveLogs);
  applyTransform();
  redrawAll();
  setTimeout(fitView, 20);
  return root;
}
