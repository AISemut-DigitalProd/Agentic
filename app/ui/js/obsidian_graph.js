const OB_COLORS = {
  hub: '#f59e0b', memory: '#3b82f6', project: '#10b981',
  agent: '#a855f7', mcp: '#ec4899', skill: '#06b6d4', note: '#94a3b8'
};

class ObsidianGraphCanvas {
  constructor(canvas, onSelect) {
    this.canvas = canvas;
    this.ctx = canvas.getContext('2d');
    this.onSelect = onSelect;
    this.nodes = []; this.edges = []; this.byId = new Map(); this.adj = new Map();
    this.cam = { x: 0, y: 0, z: 1 };
    this.hover = null; this.selected = null; this.dragNode = null; this.panning = false;
    this.lastPt = { x: 0, y: 0 }; this.filterKind = 'all'; this.query = ''; this.ticks = 0; this.raf = 0;
    this.bindEvents();
  }

  setData(graph) {
    const rawNodes = Array.isArray(graph?.nodes) ? graph.nodes : [];
    const rawEdges = Array.isArray(graph?.edges) ? graph.edges : [];
    const n = Math.max(1, rawNodes.length);
    this.nodes = rawNodes.map((node, i) => {
      const ang = (i / n) * Math.PI * 2;
      const rad = node.kind === 'hub' ? 0 : (70 + (i % 5) * 42);
      return { ...node, x: Math.cos(ang) * rad, y: Math.sin(ang) * rad, vx: 0, vy: 0, r: Math.min(16, 4.5 + Math.sqrt(node.degree || 1) * 2) };
    });
    this.byId = new Map(this.nodes.map(nd => [nd.id, nd]));
    this.edges = rawEdges.filter(e => this.byId.has(e.source) && this.byId.has(e.target));
    this.adj = new Map(this.nodes.map(nd => [nd.id, new Set()]));
    this.edges.forEach(e => { this.adj.get(e.source).add(e.target); this.adj.get(e.target).add(e.source); });
    this.ticks = 220;
    this.resetView();
    this.kick();
  }

  resetView() { this.cam = { x: 0, y: 0, z: 1 }; this.draw(); }

  setFilter(kind, query) {
    this.filterKind = kind || 'all';
    this.query = String(query || '').trim().toLowerCase();
    if (this.query) {
      const match = this.nodes.find(nd => this.visible(nd) && nd.label.toLowerCase().includes(this.query));
      if (match) { this.cam.x = -match.x; this.cam.y = -match.y; this.selected = match; }
    }
    this.draw();
  }

  visible(node) { return this.filterKind === 'all' || node.kind === this.filterKind || node.kind === 'hub'; }

  toWorld(sx, sy) {
    const w = this.canvas.clientWidth || 600;
    const h = this.canvas.clientHeight || 460;
    return { x: (sx - w / 2) / this.cam.z - this.cam.x, y: (sy - h / 2) / this.cam.z - this.cam.y };
  }

  pick(sx, sy) {
    const pt = this.toWorld(sx, sy);
    let best = null;
    let bestD = Infinity;
    for (const nd of this.nodes) {
      if (!this.visible(nd)) continue;
      const d = Math.hypot(nd.x - pt.x, nd.y - pt.y);
      if (d <= nd.r + 6 / this.cam.z && d < bestD) { best = nd; bestD = d; }
    }
    return best;
  }

  bindEvents() {
    const pos = e => { const r = this.canvas.getBoundingClientRect(); return { x: e.clientX - r.left, y: e.clientY - r.top }; };
    this.canvas.addEventListener('mousedown', e => {
      const p = pos(e);
      this.lastPt = p;
      const hit = this.pick(p.x, p.y);
      if (hit) { this.dragNode = hit; this.selected = hit; this.ticks = Math.max(this.ticks, 80); this.kick(); }
      else { this.panning = true; }
    });
    window.addEventListener('mousemove', e => {
      const p = pos(e);
      if (this.dragNode) {
        const w = this.toWorld(p.x, p.y);
        this.dragNode.x = w.x; this.dragNode.y = w.y; this.dragNode.vx = 0; this.dragNode.vy = 0;
        this.draw();
        return;
      }
      if (this.panning) {
        this.cam.x += (p.x - this.lastPt.x) / this.cam.z;
        this.cam.y += (p.y - this.lastPt.y) / this.cam.z;
        this.lastPt = p;
        this.draw();
        return;
      }
      const prev = this.hover;
      this.hover = this.pick(p.x, p.y);
      if (prev !== this.hover) this.draw();
    });
    window.addEventListener('mouseup', () => {
      if (this.dragNode) { const clicked = this.dragNode; this.dragNode = null; if (this.onSelect) this.onSelect(clicked); }
      this.panning = false;
    });
    this.canvas.addEventListener('wheel', e => {
      e.preventDefault();
      const factor = e.deltaY < 0 ? 1.12 : 0.89;
      this.cam.z = Math.max(0.25, Math.min(3.5, this.cam.z * factor));
      this.draw();
    }, { passive: false });
  }

  step() {
    const nodes = this.nodes;
    const len = nodes.length;
    for (let i = 0; i < len; i++) {
      const a = nodes[i];
      for (let j = i + 1; j < len; j++) {
        const b = nodes[j];
        let dx = b.x - a.x, dy = b.y - a.y;
        const d2 = dx * dx + dy * dy + 16;
        const f = 1400 / d2;
        const d = Math.sqrt(d2);
        dx /= d; dy /= d;
        a.vx -= dx * f; a.vy -= dy * f;
        b.vx += dx * f; b.vy += dy * f;
      }
      a.vx -= a.x * 0.012;
      a.vy -= a.y * 0.012;
    }
    for (const e of this.edges) {
      const a = this.byId.get(e.source), b = this.byId.get(e.target);
      const dx = b.x - a.x, dy = b.y - a.y;
      const d = Math.hypot(dx, dy) || 1;
      const targetLen = e.relation === 'hub' ? 110 : 68;
      const f = (d - targetLen) * 0.04;
      const fx = (dx / d) * f, fy = (dy / d) * f;
      a.vx += fx; a.vy += fy;
      b.vx -= fx; b.vy -= fy;
    }
    for (const nd of nodes) {
      if (nd === this.dragNode) continue;
      nd.vx *= 0.82; nd.vy *= 0.82;
      nd.x += Math.max(-18, Math.min(18, nd.vx));
      nd.y += Math.max(-18, Math.min(18, nd.vy));
    }
  }

  kick() {
    if (this.raf) return;
    const loop = () => {
      if (this.ticks > 0) { this.step(); this.ticks--; this.draw(); this.raf = requestAnimationFrame(loop); }
      else { this.raf = 0; this.draw(); }
    };
    this.raf = requestAnimationFrame(loop);
  }

  draw() {
    const w = this.canvas.clientWidth || 600, h = this.canvas.clientHeight || 460;
    const dpr = window.devicePixelRatio || 1;
    if (this.canvas.width !== Math.round(w * dpr) || this.canvas.height !== Math.round(h * dpr)) {
      this.canvas.width = Math.round(w * dpr);
      this.canvas.height = Math.round(h * dpr);
    }
    const ctx = this.ctx;
    ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
    ctx.clearRect(0, 0, w, h);
    ctx.save();
    ctx.translate(w / 2, h / 2);
    ctx.scale(this.cam.z, this.cam.z);
    ctx.translate(this.cam.x, this.cam.y);
    const focus = this.hover || this.selected;
    const neighbors = focus ? this.adj.get(focus.id) : null;
    const fg = getComputedStyle(document.documentElement).getPropertyValue('--fg').trim() || '#e5e7eb';
    for (const e of this.edges) {
      const a = this.byId.get(e.source), b = this.byId.get(e.target);
      if (!this.visible(a) || !this.visible(b)) continue;
      const hot = focus && (a === focus || b === focus);
      ctx.strokeStyle = hot ? (OB_COLORS[focus.kind] || '#60a5fa') : 'rgba(148,163,184,0.22)';
      ctx.lineWidth = hot ? 1.8 / this.cam.z : 1 / this.cam.z;
      ctx.beginPath(); ctx.moveTo(a.x, a.y); ctx.lineTo(b.x, b.y); ctx.stroke();
    }
    ctx.font = '11px system-ui, sans-serif';
    for (const nd of this.nodes) {
      if (!this.visible(nd)) continue;
      const match = this.query && nd.label.toLowerCase().includes(this.query);
      const dimmed = focus && nd !== focus && !(neighbors && neighbors.has(nd.id)) && !match;
      ctx.globalAlpha = dimmed ? 0.22 : 1;
      ctx.fillStyle = OB_COLORS[nd.kind] || '#94a3b8';
      ctx.beginPath(); ctx.arc(nd.x, nd.y, nd.r, 0, Math.PI * 2); ctx.fill();
      if (nd === this.selected || match) {
        ctx.strokeStyle = fg; ctx.lineWidth = 2 / this.cam.z; ctx.stroke();
      }
      if (this.cam.z > 0.72 || nd.degree >= 4 || nd === focus || match) {
        ctx.fillStyle = fg;
        ctx.fillText(nd.label, nd.x + nd.r + 4, nd.y + 3);
      }
    }
    ctx.restore();
    ctx.globalAlpha = 1;
  }
}
