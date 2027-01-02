const WF_LIVE_TAG_RE = /\[WF:([a-zA-Z0-9_-]+):(running|done|paused|failed)\]\s*([^\n\r]*)/g;
const WF_ACTION_HINTS = [
  ['open_url', /open_url|navigate|opening https?:|goto|loading page/i],
  ['sso_login', /sso|sign in|login/i],
  ['pause_user', /\botp\b|\bmfa\b|captcha|verification code|enter password|waiting for user|awaiting/i],
  ['fill', /\bfill\b|\btype\b|typing into|input text/i],
  ['select', /\bselect\b|dropdown|choose option/i],
  ['click', /\bclick\b|pressing button|submenu/i],
  ['assert_text', /assert|verify|verified|confirmed|success message/i],
  ['notify', /notify|summary|completed workflow|report/i]
];

const WF_LIVE = {
  jobId: null,
  running: false,
  startedAt: 0,
  finishedAt: 0,
  nodes: {},
  logs: [],
  activeNodeId: null,
  usedExplicit: false,
  listeners: new Set(),
  order: [],
  actions: {},
  timer: 0,
  streamBuf: '',
  reset(jobId, workflow) {
    this.jobId = jobId || null;
    this.running = Boolean(jobId);
    this.startedAt = jobId ? Date.now() : 0;
    this.finishedAt = 0;
    this.nodes = {};
    this.logs = [];
    this.activeNodeId = null;
    this.usedExplicit = false;
    this.streamBuf = '';
    this.order = (Array.isArray(workflow) ? workflow : []).map(s => s.id).filter(Boolean);
    this.actions = {};
    (Array.isArray(workflow) ? workflow : []).forEach(s => { if (s.id) this.actions[s.id] = s.action || ''; });
    if (this.timer) clearInterval(this.timer);
    if (this.running) {
      if (this.order.length) {
        this.activeNodeId = this.order[0];
        this.nodes[this.order[0]] = { status: 'running', note: 'Starting workflow…', at: Date.now() };
      }
      this.pushLog('Workflow started (' + this.order.length + ' nodes)');
      this.timer = setInterval(() => this.emit(), 1000);
    }
    this.emit();
  },
  clear() {
    if (this.timer) { clearInterval(this.timer); this.timer = 0; }
    this.jobId = null;
    this.running = false;
    this.startedAt = 0;
    this.finishedAt = 0;
    this.nodes = {};
    this.logs = [];
    this.activeNodeId = null;
    this.usedExplicit = false;
    this.emit();
  },
  pushLog(text) {
    const line = String(text || '').trim();
    if (!line) return;
    if (this.logs[this.logs.length - 1]?.text === line) return;
    const t = new Date().toLocaleTimeString([], { hour12: false, hour: '2-digit', minute: '2-digit', second: '2-digit' });
    this.logs.push({ time: t, text: line.slice(0, 140) });
    if (this.logs.length > 24) this.logs.shift();
  },
  setNode(id, status, note) {
    if (!id) return;
    if (status === 'running' && this.activeNodeId && this.activeNodeId !== id) {
      const prev = this.nodes[this.activeNodeId];
      if (prev && prev.status === 'running') {
        this.nodes[this.activeNodeId] = { ...prev, status: 'done', at: Date.now() };
      }
    }
    this.nodes[id] = { status, note: String(note || '').trim(), at: Date.now() };
    this.activeNodeId = status === 'done' ? this.activeNodeId : id;
    this.pushLog('[' + id.toUpperCase() + ' · ' + status + '] ' + (note || status));
    this.emit();
  },
  ingestText(raw) {
    if (!this.running || !raw) return;
    const chunk = String(raw);
    const text = (this.streamBuf + chunk).slice(-512);
    this.streamBuf = text;
    let matchedExplicit = false;
    WF_LIVE_TAG_RE.lastIndex = 0;
    let m;
    while ((m = WF_LIVE_TAG_RE.exec(text)) !== null) {
      matchedExplicit = true;
      this.usedExplicit = true;
      this.setNode(m[1], m[2], m[3]);
      this.streamBuf = '';
    }
    if (matchedExplicit || this.usedExplicit) return;
    const scan = chunk;
    if (/error:|failed|exception/i.test(scan) && this.activeNodeId) {
      this.setNode(this.activeNodeId, 'failed', scan.slice(0, 90));
      return;
    }
    if (/\botp\b|\bmfa\b|captcha|verification code|enter password/i.test(scan)) {
      const pauseId = this.order.find(id => this.actions[id] === 'pause_user') || this.activeNodeId;
      if (pauseId) this.setNode(pauseId, 'paused', 'Waiting for user input / OTP');
      return;
    }
    for (const [action, re] of WF_ACTION_HINTS) {
      if (!re.test(scan)) continue;
      const candidate = this.order.find(id => this.actions[id] === action && this.nodes[id]?.status !== 'done');
      if (candidate && candidate !== this.activeNodeId) {
        this.setNode(candidate, 'running', scan.slice(0, 80));
        return;
      }
    }
  },
  onHydrate(state) {
    if (!this.jobId || !state) return;
    if (state.paused || state.question || state.pendingApproval || state.awaitingReply) {
      if (this.activeNodeId && this.nodes[this.activeNodeId]?.status !== 'paused') {
        this.setNode(this.activeNodeId, 'paused', 'Waiting for approval or user reply');
      }
      return;
    }
    if (this.running && state.running === false && Date.now() - this.startedAt > 1200) {
      this.running = false;
      this.finishedAt = Date.now();
      if (this.timer) { clearInterval(this.timer); this.timer = 0; }
      const failed = Object.values(this.nodes).some(n => n.status === 'failed');
      const paused = Object.values(this.nodes).some(n => n.status === 'paused');
      if (!failed && !paused && this.activeNodeId && this.nodes[this.activeNodeId]?.status === 'running') {
        this.nodes[this.activeNodeId] = { ...this.nodes[this.activeNodeId], status: 'done', at: Date.now() };
      }
      this.pushLog(failed ? 'Workflow finished with errors' : (paused ? 'Workflow paused for user' : 'Workflow completed'));
      this.emit();
    }
  },
  elapsedText() {
    if (!this.startedAt) return '00:00';
    const end = this.finishedAt || Date.now();
    const sec = Math.max(0, Math.floor((end - this.startedAt) / 1000));
    const mm = String(Math.floor(sec / 60)).padStart(2, '0');
    const ss = String(sec % 60).padStart(2, '0');
    return mm + ':' + ss;
  },
  subscribe(fn) {
    this.listeners.add(fn);
    return () => this.listeners.delete(fn);
  },
  emit() {
    this.listeners.forEach(fn => {
      try { fn(this); } catch (_) {}
    });
  }
};

window.__wfLive = WF_LIVE;
