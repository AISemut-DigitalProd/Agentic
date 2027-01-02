const OB_COLORS = {
  hub: '#d4d6dc',
  memory: '#d96b52',
  project: '#d9a966',
  agent: '#a3c878',
  mcp: '#6ea8d8',
  skill: '#58b59a',
  note: '#b4b8c0'
};

const OB_GOLDEN_ANGLE = 2.399963229728653;

class ObsidianGraphCanvas {
  constructor(canvas, onSelect) {
    this.canvas = canvas;
    this.ctx = canvas.getContext('2d');
    this.onSelect = onSelect;
    this.nodes = [];
    this.edges = [];
    this.byId = new Map();
    this.adj = new Map();
    this.cam = { x: 0, y: 0, z: 1 };
    this.hover = null;
    this.selected = null;
    this.dragNode = null;
    this.dragMoved = false;
    this.panning = false;
    this.lastPt = { x: 0, y: 0 };
    this.filterKind = 'all';
    this.query = '';
    this.showOrphans = true;
    this.showLabels = false;
    this.showArrows = false;
    this.alpha = 0;
    this.raf = 0;
    this.bindEvents();
  }

  setData(graph) {
    const rawNodes = Array.isArray(graph?.nodes) ? graph.nodes : [];
    const rawEdges = Array.isArray(graph?.edges) ? graph.edges : [];
    const nodeIds = new Set(rawNodes.map(n => n.id));
    const validEdges = rawEdges.filter(e => nodeIds.has(e.source) && nodeIds.has(e.target) && e.source !== e.target);

    const degMap = new Map(rawNodes.map(n => [n.id, 0]));
    const adj = new Map(rawNodes.map(n => [n.id, new Set()]));
    validEdges.forEach(e => {
      adj.get(e.source).add(e.target);
      adj.get(e.target).add(e.source);
      degMap.set(e.source, (degMap.get(e.source) || 0) + 1);
      degMap.set(e.target, (degMap.get(e.target) || 0) + 1);
    });

    this.nodes = rawNodes.map(node => {
      const degree = degMap.get(node.id) || 0;
      const isHub = node.kind === 'hub' || degree >= 10;
      const r = degree === 0
        ? 2.4
        : Math.min(10.5, 2.5 + Math.log2(1 + degree) * 1.45 + (isHub ? 1.0 : 0));
      return {
        ...node,
        degree,
        isHub,
        isOrphan: degree === 0,
        x: 0, y: 0, vx: 0, vy: 0,
        homeX: 0, homeY: 0,
        r
      };
    });
    this.byId = new Map(this.nodes.map(nd => [nd.id, nd]));
    this.edges = validEdges;
    this.adj = adj;

    this.seedObsidianLayout();
    // Run fast initial relaxation so the graph opens already crisp and symmetrical
    for (let i = 0; i < 140; i++) {
      this.step(Math.max(0.06, 0.9 * Math.pow(0.975, i)));
    }
    this.alpha = 0.25;
    this.fitToView();
    this.kick();
  }

  seedObsidianLayout() {
    const hubs = [];
    const multi = [];
    const leavesByParent = new Map();
    const orphans = [];

    for (const nd of this.nodes) {
      if (nd.isOrphan) {
        orphans.push(nd);
      } else if (nd.isHub || nd.degree >= 6) {
        hubs.push(nd);
      } else if (nd.degree === 1) {
        const parentId = [...this.adj.get(nd.id)][0];
        if (!leavesByParent.has(parentId)) leavesByParent.set(parentId, []);
        leavesByParent.get(parentId).push(nd);
      } else {
        multi.push(nd);
      }
    }

    hubs.sort((a, b) => b.degree - a.degree);
    const placed = new Set();

    // Place primary hubs cleanly on a golden-angle sunflower spiral grouped by top/bottom zones
    const coreKinds = new Set(['memory', 'project', 'agent', 'mcp', 'skill']);
    const topHubs = hubs.filter(h => !coreKinds.has(h.kind) || h.kind === 'hub' || h.kind === 'note');
    const bottomHubs = hubs.filter(h => !topHubs.includes(h));

    const placeHubGroup = (group, centerY, spread) => {
      group.forEach((h, i) => {
        const leafCount = (leavesByParent.get(h.id) || []).length;
        const clusterR = 26 + Math.sqrt(leafCount) * 8.5;
        const ringR = i === 0 ? 0 : Math.sqrt(i) * (spread + Math.min(48, clusterR * 0.45));
        const ang = i * OB_GOLDEN_ANGLE;
        h.x = Math.cos(ang) * ringR * 1.15;
        h.y = centerY + Math.sin(ang) * ringR * 0.85;
        placed.add(h.id);
      });
    };

    const hasBothZones = topHubs.length > 0 && bottomHubs.length > 0;
    if (hasBothZones) {
      placeHubGroup(topHubs, -135, 115);
      placeHubGroup(bottomHubs, 145, 95);
    } else {
      placeHubGroup(hubs, 0, 110);
    }

    // Seed remaining multi-link nodes around neighbors (or spiral if no hubs)
    if (hubs.length === 0) {
      multi.forEach((nd, i) => {
        const r = 18 + Math.sqrt(i) * 18;
        const ang = i * OB_GOLDEN_ANGLE;
        nd.x = Math.cos(ang) * r;
        nd.y = Math.sin(ang) * r;
        placed.add(nd.id);
      });
    } else {
      multi.forEach((nd, i) => {
        let sx = 0, sy = 0, c = 0;
        for (const nbId of this.adj.get(nd.id)) {
          if (placed.has(nbId)) {
            const nb = this.byId.get(nbId);
            sx += nb.x; sy += nb.y; c++;
          }
        }
        const ang = i * OB_GOLDEN_ANGLE;
        if (c > 0) {
          nd.x = sx / c + Math.cos(ang) * 26;
          nd.y = sy / c + Math.sin(ang) * 26;
        } else {
          const r = 50 + Math.sqrt(i) * 18;
          nd.x = Math.cos(ang) * r;
          nd.y = Math.sin(ang) * r;
        }
        placed.add(nd.id);
      });
    }

    // Bloom single-link leaf nodes into crisp dandelion/sunflower radial halos around their parent
    leavesByParent.forEach((leaves, parentId) => {
      const parent = this.byId.get(parentId);
      if (!parent) return;
      const baseR = parent.r + 16;
      leaves.forEach((leaf, i) => {
        const ringR = baseR + Math.sqrt(i + 0.5) * 9.8;
        const ang = i * OB_GOLDEN_ANGLE;
        leaf.x = parent.x + Math.cos(ang) * ringR;
        leaf.y = parent.y + Math.sin(ang) * ringR;
      });
    });

    // Place disconnected orphans in balanced left & right outer crescent arcs
    let maxR = 160;
    for (const nd of this.nodes) {
      if (nd.isOrphan) continue;
      const d = Math.hypot(nd.x, nd.y);
      if (d > maxR) maxR = d;
    }
    const arcBase = Math.max(210, maxR + 68);
    orphans.forEach((nd, i) => {
      const side = i % 2 === 0 ? -1 : 1;
      const k = Math.floor(i / 2);
      const totalSide = Math.max(1, Math.ceil(orphans.length / 2));
      const band = k % 4;
      const t = (k / totalSide) - 0.5;
      const angle = (side < 0 ? Math.PI : 0) + t * 1.38;
      const radius = arcBase + band * 14 + ((k * 7) % 11);
      nd.x = Math.cos(angle) * radius * 1.08;
      nd.y = Math.sin(angle) * radius * 0.94;
      nd.homeX = nd.x;
      nd.homeY = nd.y;
    });
  }

  fitToView() {
    const w = this.canvas.clientWidth || 720;
    const h = this.canvas.clientHeight || 560;
    let minX = Infinity, maxX = -Infinity, minY = Infinity, maxY = -Infinity;
    let count = 0;
    for (const nd of this.nodes) {
      if (!this.visible(nd)) continue;
      minX = Math.min(minX, nd.x - nd.r);
      maxX = Math.max(maxX, nd.x + nd.r);
      minY = Math.min(minY, nd.y - nd.r);
      maxY = Math.max(maxY, nd.y + nd.r);
      count++;
    }
    if (!count) {
      this.cam = { x: 0, y: 0, z: 1 };
      this.draw();
      return;
    }
    const bw = Math.max(80, maxX - minX + 60);
    const bh = Math.max(80, maxY - minY + 60);
    const z = Math.max(0.18, Math.min(2.2, Math.min(w / bw, h / bh) * 0.92));
    this.cam.z = z;
    this.cam.x = -(minX + maxX) / 2;
    this.cam.y = -(minY + maxY) / 2;
    this.draw();
  }

  resetView() { this.fitToView(); }

  setOptions(opts) {
    if (typeof opts.showOrphans === 'boolean') this.showOrphans = opts.showOrphans;
    if (typeof opts.showLabels === 'boolean') this.showLabels = opts.showLabels;
    if (typeof opts.showArrows === 'boolean') this.showArrows = opts.showArrows;
    this.draw();
  }

  setFilter(kind, query) {
    this.filterKind = kind || 'all';
    this.query = String(query || '').trim().toLowerCase();
    if (this.query) {
      const match = this.nodes.find(nd => this.visible(nd) && nd.label.toLowerCase().includes(this.query));
      if (match) {
        this.cam.x = -match.x;
        this.cam.y = -match.y;
        this.cam.z = Math.max(this.cam.z, 1.35);
        this.selected = match;
      }
    }
    this.draw();
  }

  visible(node) {
    if (!node) return false;
    if (node.isOrphan && !this.showOrphans) return false;
    return this.filterKind === 'all' || node.kind === this.filterKind || node.kind === 'hub';
  }

  toWorld(sx, sy) {
    const w = this.canvas.clientWidth || 720;
    const h = this.canvas.clientHeight || 560;
    return { x: (sx - w / 2) / this.cam.z - this.cam.x, y: (sy - h / 2) / this.cam.z - this.cam.y };
  }

  pick(sx, sy) {
    const pt = this.toWorld(sx, sy);
    let best = null;
    let bestD = Infinity;
    const hitPad = 5 / this.cam.z;
    for (const nd of this.nodes) {
      if (!this.visible(nd)) continue;
      const d = Math.hypot(nd.x - pt.x, nd.y - pt.y);
      if (d <= nd.r + hitPad && d < bestD) { best = nd; bestD = d; }
    }
    return best;
  }

  bindEvents() {
    const pos = e => {
      const r = this.canvas.getBoundingClientRect();
      return { x: e.clientX - r.left, y: e.clientY - r.top };
    };
    this.canvas.addEventListener('mousedown', e => {
      const p = pos(e);
      this.lastPt = p;
      this.dragMoved = false;
      const hit = this.pick(p.x, p.y);
      if (hit) {
        this.dragNode = hit;
        this.selected = hit;
        this.alpha = Math.max(this.alpha, 0.25);
        this.kick();
      } else {
        this.panning = true;
      }
    });
    window.addEventListener('mousemove', e => {
      const p = pos(e);
      if (this.dragNode) {
        this.dragMoved = true;
        const w = this.toWorld(p.x, p.y);
        this.dragNode.x = w.x;
        this.dragNode.y = w.y;
        this.dragNode.vx = 0;
        this.dragNode.vy = 0;
        if (this.dragNode.isOrphan) {
          this.dragNode.homeX = w.x;
          this.dragNode.homeY = w.y;
        }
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
      const r = this.canvas.getBoundingClientRect();
      if (p.x < 0 || p.y < 0 || p.x > r.width || p.y > r.height) return;
      const prev = this.hover;
      this.hover = this.pick(p.x, p.y);
      this.canvas.style.cursor = this.hover ? 'pointer' : 'grab';
      if (prev !== this.hover) this.draw();
    });
    window.addEventListener('mouseup', () => {
      if (this.dragNode) {
        const clicked = this.dragNode;
        this.dragNode = null;
        if (this.onSelect) this.onSelect(clicked);
      }
      this.panning = false;
    });
    this.canvas.addEventListener('wheel', e => {
      e.preventDefault();
      const p = pos(e);
      const before = this.toWorld(p.x, p.y);
      const factor = e.deltaY < 0 ? 1.14 : 0.87;
      this.cam.z = Math.max(0.15, Math.min(5, this.cam.z * factor));
      const after = this.toWorld(p.x, p.y);
      this.cam.x += after.x - before.x;
      this.cam.y += after.y - before.y;
      this.draw();
    }, { passive: false });
  }

  step(alpha) {
    const nodes = this.nodes;
    const len = nodes.length;
    if (!len) return;

    // Spatial hash grid for fast O(n) local repulsion & collision avoidance
    const cellSize = 46;
    const buckets = new Map();
    for (let i = 0; i < len; i++) {
      const nd = nodes[i];
      const cx = Math.floor(nd.x / cellSize);
      const cy = Math.floor(nd.y / cellSize);
      const key = cx + ',' + cy;
      let list = buckets.get(key);
      if (!list) { list = []; buckets.set(key, list); }
      list.push(i);
    }

    for (let i = 0; i < len; i++) {
      const a = nodes[i];
      const cx = Math.floor(a.x / cellSize);
      const cy = Math.floor(a.y / cellSize);
      for (let ox = -1; ox <= 1; ox++) {
        for (let oy = -1; oy <= 1; oy++) {
          const list = buckets.get((cx + ox) + ',' + (cy + oy));
          if (!list) continue;
          for (let k = 0; k < list.length; k++) {
            const j = list[k];
            if (j <= i) continue;
            const b = nodes[j];
            let dx = b.x - a.x;
            let dy = b.y - a.y;
            let d2 = dx * dx + dy * dy;
            if (d2 < 0.01) { dx = 0.7; dy = 0.3; d2 = 0.58; }
            const d = Math.sqrt(d2);
            const minDist = a.r + b.r + (a.isOrphan && b.isOrphan ? 5.5 : 4.2);
            const nx = dx / d;
            const ny = dy / d;

            if (d < minDist) {
              const push = (minDist - d) * 0.42 * alpha;
              a.vx -= nx * push; a.vy -= ny * push;
              b.vx += nx * push; b.vy += ny * push;
            } else if (d < cellSize && (!a.isOrphan && !b.isOrphan)) {
              const rep = (24 / (d2 + 12)) * alpha;
              a.vx -= nx * rep; a.vy -= ny * rep;
              b.vx += nx * rep; b.vy += ny * rep;
            }
          }
        }
      }

      if (a.isOrphan) {
        a.vx += (a.homeX - a.x) * 0.08 * alpha;
        a.vy += (a.homeY - a.y) * 0.08 * alpha;
      } else {
        const pull = a.isHub ? 0.008 : 0.003;
        a.vx -= a.x * pull * alpha;
        a.vy -= a.y * pull * alpha;
      }
    }

    // Soft spring links (tight radial spokes for leaves, wider bridges for hubs)
    for (let i = 0; i < this.edges.length; i++) {
      const e = this.edges[i];
      const a = this.byId.get(e.source);
      const b = this.byId.get(e.target);
      if (!a || !b) continue;
      const dx = b.x - a.x;
      const dy = b.y - a.y;
      const d = Math.hypot(dx, dy) || 1;
      const isSpoke = a.degree === 1 || b.degree === 1;
      const targetLen = isSpoke ? Math.max(22, a.r + b.r + 18) : (a.isHub && b.isHub ? 135 : 68);
      const stiffness = isSpoke ? 0.065 : 0.025;
      const f = (d - targetLen) * stiffness * alpha;
      const fx = (dx / d) * f;
      const fy = (dy / d) * f;
      const wA = a.isHub && !b.isHub ? 0.15 : 1;
      const wB = b.isHub && !a.isHub ? 0.15 : 1;
      a.vx += fx * wA; a.vy += fy * wA;
      b.vx -= fx * wB; b.vy -= fy * wB;
    }

    for (let i = 0; i < len; i++) {
      const nd = nodes[i];
      if (nd === this.dragNode) continue;
      nd.vx *= 0.78;
      nd.vy *= 0.78;
      nd.x += Math.max(-14, Math.min(14, nd.vx));
      nd.y += Math.max(-14, Math.min(14, nd.vy));
    }
  }

  kick() {
    if (this.raf) return;
    const loop = () => {
      if (this.alpha > 0.015) {
        this.step(this.alpha);
        this.alpha *= 0.94;
        this.draw();
        this.raf = requestAnimationFrame(loop);
      } else {
        this.alpha = 0;
        this.raf = 0;
        this.draw();
      }
    };
    this.raf = requestAnimationFrame(loop);
  }

  draw() {
    const w = this.canvas.clientWidth || 720;
    const h = this.canvas.clientHeight || 560;
    const dpr = window.devicePixelRatio || 1;
    if (this.canvas.width !== Math.round(w * dpr) || this.canvas.height !== Math.round(h * dpr)) {
      this.canvas.width = Math.round(w * dpr);
      this.canvas.height = Math.round(h * dpr);
    }

    const theme = document.documentElement.dataset.theme || '';
    const isLight = theme === 'light' || theme === 'sakura';
    const baseEdge = isLight ? 'rgba(90,95,108,0.22)' : 'rgba(170,174,184,0.22)';
    const dimEdge = isLight ? 'rgba(90,95,108,0.06)' : 'rgba(170,174,184,0.05)';
    const labelColor = isLight ? '#22242a' : '#e6e8ee';
    const ringColor = isLight ? '#181a1e' : '#f4f6fa';

    const ctx = this.ctx;
    ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
    ctx.clearRect(0, 0, w, h);
    ctx.save();
    ctx.translate(w / 2, h / 2);
    ctx.scale(this.cam.z, this.cam.z);
    ctx.translate(this.cam.x, this.cam.y);

    const focus = this.hover || this.selected;
    const neighbors = focus ? this.adj.get(focus.id) : null;
    const hasQuery = Boolean(this.query);
    const arrowLen = 5.5 / this.cam.z;

    // Pass 1: dim / normal edges
    ctx.lineWidth = Math.max(0.55, 0.85 / this.cam.z);
    ctx.strokeStyle = (focus || hasQuery) ? dimEdge : baseEdge;
    ctx.beginPath();
    for (let i = 0; i < this.edges.length; i++) {
      const e = this.edges[i];
      const a = this.byId.get(e.source);
      const b = this.byId.get(e.target);
      if (!this.visible(a) || !this.visible(b)) continue;
      if (focus && (a === focus || b === focus)) continue;
      ctx.moveTo(a.x, a.y);
      ctx.lineTo(b.x, b.y);
    }
    ctx.stroke();

    // Pass 2: highlighted focus edges (+ optional arrows)
    if (focus) {
      const hiColor = OB_COLORS[focus.kind] || '#d9a966';
      ctx.strokeStyle = hiColor;
      ctx.globalAlpha = 0.85;
      ctx.lineWidth = Math.max(0.9, 1.35 / this.cam.z);
      ctx.beginPath();
      for (let i = 0; i < this.edges.length; i++) {
        const e = this.edges[i];
        const a = this.byId.get(e.source);
        const b = this.byId.get(e.target);
        if (!this.visible(a) || !this.visible(b)) continue;
        if (a !== focus && b !== focus) continue;
        ctx.moveTo(a.x, a.y);
        ctx.lineTo(b.x, b.y);
      }
      ctx.stroke();
      ctx.globalAlpha = 1;
    }

    if (this.showArrows && this.cam.z > 0.45) {
      ctx.fillStyle = focus ? (OB_COLORS[focus.kind] || '#d9a966') : baseEdge;
      for (let i = 0; i < this.edges.length; i++) {
        const e = this.edges[i];
        const a = this.byId.get(e.source);
        const b = this.byId.get(e.target);
        if (!this.visible(a) || !this.visible(b)) continue;
        if (focus && a !== focus && b !== focus) continue;
        const ang = Math.atan2(b.y - a.y, b.x - a.x);
        const tx = b.x - Math.cos(ang) * (b.r + 2);
        const ty = b.y - Math.sin(ang) * (b.r + 2);
        ctx.beginPath();
        ctx.moveTo(tx, ty);
        ctx.lineTo(tx - arrowLen * Math.cos(ang - 0.42), ty - arrowLen * Math.sin(ang - 0.42));
        ctx.lineTo(tx - arrowLen * Math.cos(ang + 0.42), ty - arrowLen * Math.sin(ang + 0.42));
        ctx.closePath();
        ctx.fill();
      }
    }

    // Pass 3: crisp nodes
    for (let i = 0; i < this.nodes.length; i++) {
      const nd = this.nodes[i];
      if (!this.visible(nd)) continue;
      const match = hasQuery && nd.label.toLowerCase().includes(this.query);
      const isFocus = nd === focus;
      const isNeighbor = Boolean(neighbors && neighbors.has(nd.id));
      const dimmed = (focus && !isFocus && !isNeighbor && !match) || (!focus && hasQuery && !match);
      ctx.globalAlpha = dimmed ? 0.14 : 1;
      ctx.fillStyle = OB_COLORS[nd.kind] || '#b4b8c0';
      ctx.beginPath();
      ctx.arc(nd.x, nd.y, isFocus ? nd.r * 1.25 : nd.r, 0, Math.PI * 2);
      ctx.fill();
      if (nd === this.selected || match || isFocus) {
        ctx.strokeStyle = ringColor;
        ctx.lineWidth = Math.max(1, 1.6 / this.cam.z);
        ctx.stroke();
      }
    }

    // Pass 4: disciplined Obsidian labels
    const fontSize = Math.max(9.5, Math.min(12.5, 11 / Math.sqrt(this.cam.z)));
    ctx.font = '500 ' + fontSize + 'px "Inter", system-ui, sans-serif';
    ctx.textBaseline = 'middle';
    for (let i = 0; i < this.nodes.length; i++) {
      const nd = this.nodes[i];
      if (!this.visible(nd)) continue;
      const match = hasQuery && nd.label.toLowerCase().includes(this.query);
      const isFocus = nd === focus;
      const isNeighbor = Boolean(neighbors && neighbors.has(nd.id));
      const show = isFocus
        || match
        || (focus && isNeighbor && this.cam.z > 0.35)
        || (this.showLabels && (this.cam.z > 0.55 || nd.isHub))
        || (!focus && !hasQuery && (this.cam.z >= 1.25 || (nd.degree >= 12 && this.cam.z >= 0.7)));
      if (!show) continue;
      ctx.globalAlpha = isFocus || match ? 1 : (focus ? 0.85 : Math.min(0.92, (this.cam.z - 0.35) * 1.2));
      const text = nd.label.length > 34 && !isFocus ? nd.label.slice(0, 32) + '…' : nd.label;
      ctx.fillStyle = labelColor;
      ctx.fillText(text, nd.x + nd.r + 4 / this.cam.z, nd.y);
    }

    ctx.restore();
    ctx.globalAlpha = 1;
  }
}
