const MOTION_PAGE = {
  name: 'motion',
  group: 'motion',
  icon: 'film',
  title: 'Motion Studio',
  description: 'Plan the script and storyboard first, then build and render with your chosen engine.',
  projects: [],
  toolchain: { cli: {}, mcps: {}, skills: {} },
  active: null,
  query: '',
  page: 1,
  pageSize: 9,
  showJson: false,
  chatDraft: '',
  setup(view) {
    this.view = view;
    this.newBtn = pgButton('New project', 'primary small', () => this.createAndOpen(), 'plus');
    this.backBtn = pgButton('All projects', 'secondary small', () => { this.active = null; this.render(); }, 'back');
    this.ideBtn = pgButton('Open in IDE', 'secondary small', () => this.openIde(), 'terminal');
    this.saveBtn = pgButton('Save', 'primary small', () => this.save(), 'check');
    view.actions.append(this.backBtn, this.ideBtn, this.saveBtn, this.newBtn);
    this.search = pgSearchBar('Filter projects…', q => {
      this.query = q.toLowerCase();
      this.page = 1;
      this.render();
    });
    view.head.after(this.search.bar);
    this.body = view.body;
  },
  open() { send({ op: 'motionPage' }); },
  createAndOpen(engineId) {
    this.active = motionNewProject();
    if (engineId && MOTION_ENGINE_MAP[engineId]) this.active.engine = engineId;
    this.showJson = false;
    this.chatDraft = '';
    this.render();
  },
  save() {
    if (!this.active) return;
    if (!this.active.name.trim()) return pgToast('Enter a project name first.', 'danger');
    send({ op: 'motionSave', project: this.active });
  },
  openIde() {
    if (!this.active?.folder?.trim()) return pgToast('Pick a project folder first.', 'danger');
    send({ op: 'motionOpenInIde', folder: this.active.folder, name: this.active.name });
  },
  runStage(stage, msg) {
    if (!this.active) return;
    if (!this.active.name.trim()) return pgToast('Enter a project name first.', 'danger');
    this.active.stage = stage || this.active.stage;
    send({ op: 'motionRunStage', project: this.active, stage: this.active.stage, instruction: msg || this.chatDraft || '' });
    this.chatDraft = '';
  },
  nextStage() {
    if (!this.active) return;
    const idx = MOTION_STAGES.findIndex(s => s.id === this.active.stage);
    if (idx >= 0 && idx < MOTION_STAGES.length - 1) {
      this.active.stage = MOTION_STAGES[idx + 1].id;
      this.save();
      this.render();
    }
  },
  render() {
    const inStudio = Boolean(this.active);
    this.backBtn.hidden = !inStudio;
    this.ideBtn.hidden = !inStudio;
    this.saveBtn.hidden = !inStudio;
    this.newBtn.hidden = inStudio;
    this.search.bar.hidden = inStudio || !this.projects.length;
    if (inStudio) this.renderStudio();
    else this.renderList();
  },
  renderList() {
    const all = this.projects || [];
    const cli = this.toolchain?.cli || {};
    const hud = pgEl('div', 'mot-hud');
    const dot = ok => '<i class="mot-dot' + (ok ? ' ok' : '') + '"></i>';
    hud.innerHTML =
      '<span><b>' + all.length + '</b> project' + (all.length === 1 ? '' : 's') + '</span>' +
      '<span class="mot-hud-sep">/</span>' +
      '<span>' + dot(cli.ffmpeg) + 'ffmpeg</span>' +
      '<span>' + dot(cli.node) + 'node</span>' +
      '<span>' + dot(cli.manim) + 'manim</span>' +
      '<span>' + dot(cli.whisper) + 'whisper</span>' +
      '<span class="mot-hud-end">1 render worker · draft-first</span>';

    const blocks = [hud];
    if (all.length) {
      const q = this.query || '';
      const filtered = all.filter(p => !q || [p.name, p.engine, p.stage, p.brief?.style, p.brief?.goal].join(' ').toLowerCase().includes(q));
      const secHead = pgEl('div', 'mot-sec-head');
      secHead.append(pgEl('span', 'mot-sec-title', 'Recent productions'), pgEl('span', 'mot-sec-count', String(filtered.length)));
      blocks.push(secHead);
      if (!filtered.length) {
        blocks.push(pgEmpty('No matching projects', 'Clear the filter or start from an engine below.', 'search'));
      } else {
        const slice = pgPageSlice(filtered, this.page, this.pageSize);
        this.page = slice.page;
        const grid = pgEl('div', 'mot-proj-grid');
        slice.items.forEach(p => grid.append(motionProjectCard(p)));
        blocks.push(grid);
        if (slice.pages > 1 || slice.total > 9) {
          blocks.push(pgPagerBar(slice, n => { this.page = n; this.render(); }, n => { this.pageSize = n; this.page = 1; this.render(); }, [9, 18, 36]));
        }
      }
    }
    blocks.push(motionEngineGallery(all.length > 0));
    this.body.replaceChildren(...blocks);
  },
  renderStudio() {
    const p = this.active;
    const wrap = pgEl('div', 'mot-studio');
    wrap.append(motionBuildLeftRail(p), motionBuildCenter(p), motionBuildRightChat(p));
    this.body.replaceChildren(wrap);
  }
};

function motionEngineGallery(compact) {
  const wrap = pgEl('section', 'mot-gallery');
  const head = pgEl('div', 'mot-sec-head');
  head.append(
    pgEl('span', 'mot-sec-title', compact ? 'Start from an engine' : 'Choose an engine to begin'),
    pgEl('span', 'mot-sec-sub', 'Click any engine to open a pre-configured storyboard workspace.')
  );
  const grid = pgEl('div', 'mot-eng-grid');
  MOTION_ENGINES.forEach(e => {
    const card = pgEl('button', 'mot-eng-card');
    card.type = 'button';
    card.style.setProperty('--eng-accent', e.accent || 'var(--acc)');
    card.onclick = () => MOTION_PAGE.createAndOpen(e.id);

    const media = pgEl('div', 'mot-eng-media');
    const img = pgEl('img', 'mot-eng-img');
    img.src = e.image;
    img.alt = e.name + ' illustration';
    img.loading = 'lazy';
    const tag = pgEl('span', 'mot-eng-tag', e.lang);
    media.append(img, tag);

    const body = pgEl('div', 'mot-eng-body');
    const top = pgEl('div', 'mot-eng-head');
    top.append(pgEl('span', 'mot-eng-name', e.name), pgEl('span', 'mot-eng-lic', e.license));
    const desc = pgEl('p', 'mot-eng-desc', e.desc);
    const cta = pgEl('div', 'mot-eng-cta');
    cta.append(pgEl('span', '', 'Start project'), pgEl('span', 'mot-eng-arrow', '→'));
    body.append(top, desc, cta);
    card.append(media, body);
    grid.append(card);
  });
  wrap.append(head, grid);
  return wrap;
}

function motionProjectCard(p) {
  const eng = MOTION_ENGINE_MAP[p.engine] || MOTION_ENGINES[0];
  const stg = MOTION_STAGES.find(s => s.id === p.stage) || MOTION_STAGES[0];
  const card = pgEl('article', 'mot-proj-card');
  card.style.setProperty('--eng-accent', eng.accent || 'var(--acc)');

  const thumb = pgEl('div', 'mot-proj-thumb');
  const img = pgEl('img', 'mot-proj-img');
  img.src = eng.image;
  img.alt = '';
  const stPill = pgEl('span', 'mot-proj-stage', stg.num + '/6 · ' + stg.short);
  thumb.append(img, stPill);

  const body = pgEl('div', 'mot-proj-body');
  const head = pgEl('div', 'mot-proj-head');
  const t = pgEl('h4', 'mot-proj-title', p.name || 'Untitled');
  t.title = p.name || '';
  head.append(t, pgEl('span', 'mot-proj-eng', eng.name));

  const spec = pgEl('div', 'mot-proj-spec', [
    p.brief?.ratio || '9:16',
    (p.brief?.durationSec || 30) + 's',
    (p.scenes?.length || 0) + ' scenes'
  ].join('  ·  '));

  const foot = pgEl('div', 'mot-proj-foot');
  const openBtn = pgButton('Open studio', 'secondary small', () => {
    MOTION_PAGE.active = JSON.parse(JSON.stringify(p));
    MOTION_PAGE.render();
  }, 'film');
  const delBtn = pgIconButton('trash', 'Delete project', () => pgConfirm(
    'Delete project?',
    'Remove "' + p.name + '" from Motion Studio? Files on disk stay intact.',
    'Delete',
    () => send({ op: 'motionDelete', id: p.id })
  ), 'danger');
  foot.append(pgEl('span', 'mot-proj-time', p.updatedAt ? pgTime(p.updatedAt) : 'Draft'), Object.assign(pgEl('div', 'pg-actions'), {}));
  foot.lastChild.append(openBtn, delBtn);

  body.append(head, spec, foot);
  card.append(thumb, body);
  return card;
}

function motionBuildLeftRail(p) {
  const eng = MOTION_ENGINE_MAP[p.engine] || MOTION_ENGINES[0];
  const rail = pgEl('aside', 'mot-rail');
  rail.style.setProperty('--eng-accent', eng.accent || 'var(--acc)');

  const banner = pgEl('div', 'mot-rail-banner');
  const bImg = pgEl('img', '');
  bImg.src = eng.image;
  bImg.alt = eng.name;
  const bOverlay = pgEl('div', 'mot-rail-banner-cap');
  bOverlay.append(pgEl('b', '', eng.name), pgEl('span', '', eng.lang));
  banner.append(bImg, bOverlay);
  rail.append(banner);

  const nameIn = pgInput('text', 'Project name', p.name);
  nameIn.oninput = () => { p.name = nameIn.value; };
  rail.append(pgField('Title', nameIn));

  const stepper = pgEl('div', 'mot-steps');
  stepper.append(pgEl('div', 'mot-rail-lbl', 'Production flow'));
  MOTION_STAGES.forEach(st => {
    const on = p.stage === st.id;
    const done = (st.id === 'brief' && Boolean(p.brief?.goal))
      || (st.id === 'script' && Boolean(p.script?.trim()))
      || (st.id === 'storyboard' && (p.scenes?.length || 0) > 0);
    const btn = pgEl('button', 'mot-step' + (on ? ' on' : '') + (done ? ' done' : ''));
    btn.type = 'button';
    btn.onclick = () => { p.stage = st.id; MOTION_PAGE.renderStudio(); };
    btn.append(pgEl('span', 'mot-step-num', done && !on ? '✓' : st.num), pgEl('span', 'mot-step-lbl', st.label));
    stepper.append(btn);
  });
  rail.append(stepper);

  const engBox = pgEl('div', 'mot-eng-list');
  engBox.append(pgEl('div', 'mot-rail-lbl', 'Switch engine'));
  MOTION_ENGINES.forEach(e => {
    const b = pgEl('button', 'mot-eng-opt' + (p.engine === e.id ? ' on' : ''));
    b.type = 'button';
    b.style.setProperty('--eng-accent', e.accent || 'var(--acc)');
    b.onclick = () => { p.engine = e.id; MOTION_PAGE.renderStudio(); };
    const th = pgEl('img', 'mot-eng-mini');
    th.src = e.image;
    th.alt = '';
    const info = pgEl('span', 'mot-eng-opt-txt');
    info.append(pgEl('b', '', e.name), pgEl('small', '', e.lang));
    b.append(th, info);
    engBox.append(b);
  });
  rail.append(engBox);

  const tc = pgEl('div', 'mot-tc');
  tc.append(pgEl('div', 'mot-rail-lbl', 'Environment'));
  const cli = MOTION_PAGE.toolchain?.cli || {};
  const mcps = MOTION_PAGE.toolchain?.mcps || {};
  const rows = pgEl('div', 'mot-tc-list');
  [['node', cli.node], ['ffmpeg', cli.ffmpeg], ['manim', cli.manim], ['whisper', cli.whisper], ['remotion MCP', mcps.remotion], ['ffmpeg MCP', mcps.ffmpeg]].forEach(([lbl, ok]) => {
    const r = pgEl('span', 'mot-tc-item' + (ok ? ' ok' : ''));
    r.innerHTML = '<i class="mot-dot' + (ok ? ' ok' : '') + '"></i>';
    r.append(pgEl('span', '', lbl));
    rows.append(r);
  });
  tc.append(rows, pgButton('Motion MCPs', 'ghost small', () => {
    if (typeof MARKETPLACE_PAGE !== 'undefined') {
      MARKETPLACE_PAGE.tab = 'plugins';
      MARKETPLACE_PAGE.query = 'motion';
      if (MARKETPLACE_PAGE.search) MARKETPLACE_PAGE.search.value = 'motion';
      if (MARKETPLACE_PAGE.tabs) MARKETPLACE_PAGE.tabs.select('plugins');
      shellOpenByName('marketplace');
    }
  }, 'plug'));
  rail.append(tc);
  return rail;
}

function motionBuildCenter(p) {
  const main = pgEl('section', 'mot-center');
  const stage = MOTION_STAGES.find(s => s.id === p.stage) || MOTION_STAGES[0];
  const head = pgEl('div', 'mot-stage-head');
  head.append(
    pgEl('span', 'mot-stage-kicker', 'Stage 0' + stage.num + ' / 06'),
    pgEl('h3', 'mot-stage-title', stage.label),
    pgEl('p', 'mot-stage-desc', stage.desc)
  );
  main.append(head);

  if (p.stage === 'brief') main.append(motionStageBrief(p));
  else if (p.stage === 'script') main.append(motionStageScript(p));
  else if (p.stage === 'storyboard') main.append(motionStageStoryboard(p));
  else if (p.stage === 'audio') main.append(motionStageAudio(p));
  else if (p.stage === 'build') main.append(motionStageBuild(p));
  else main.append(motionStageRender(p));
  return main;
}

function motionStageBrief(p) {
  const box = pgEl('div', 'mot-form');
  const goalIn = pgEl('textarea', 'pg-input mot-area');
  goalIn.placeholder = 'Describe the film: audience, hook, key message, and closing call to action.';
  goalIn.value = p.brief.goal || '';
  goalIn.oninput = () => { p.brief.goal = goalIn.value; };

  const folderRow = pgEl('div', 'pg-inline-row');
  const folderIn = pgInput('text', '/path/to/motion-project', p.folder || '');
  folderIn.oninput = () => { p.folder = folderIn.value; };
  folderRow.append(folderIn, pgButton('Choose folder', 'secondary small', () => send({ op: 'motionPickFolder', prompt: 'Select Motion project folder' }), 'folder'));

  const ratioRow = pgEl('div', 'mot-chips');
  MOTION_RATIOS.forEach(r => {
    const b = pgEl('button', 'mot-chip' + (p.brief.ratio === r ? ' on' : ''), r + '  ' + motionDimsForRatio(r));
    b.type = 'button';
    b.onclick = () => { p.brief.ratio = r; MOTION_PAGE.renderStudio(); };
    ratioRow.append(b);
  });

  const durIn = pgInput('number', '30', p.brief.durationSec || 30);
  durIn.min = 5;
  durIn.oninput = () => { p.brief.durationSec = Math.max(5, Number(durIn.value) || 30); };
  const fpsSel = pgEl('select', 'pg-input');
  MOTION_FPS.forEach(f => fpsSel.append(Object.assign(pgEl('option', '', f + ' fps'), { value: String(f), selected: (p.brief.fps || 30) === f })));
  fpsSel.onchange = () => { p.brief.fps = Number(fpsSel.value) || 30; };
  const platIn = pgInput('text', 'IG Reels / TikTok / YouTube', p.brief.platform || '');
  platIn.oninput = () => { p.brief.platform = platIn.value; };
  const grid = pgEl('div', 'pg-grid');
  grid.append(pgField('Duration (sec)', durIn), pgField('Frame rate', fpsSel), pgField('Destination', platIn));

  const styleRow = pgEl('div', 'mot-chips');
  MOTION_STYLES.forEach(st => {
    const b = pgEl('button', 'mot-chip' + (p.brief.style === st ? ' on' : ''), st);
    b.type = 'button';
    b.onclick = () => { p.brief.style = st; MOTION_PAGE.renderStudio(); };
    styleRow.append(b);
  });

  const palIn = pgInput('text', 'Graphite #12151C, chalk #E8EAF0, emerald #34C795', p.brief.palette || '');
  palIn.oninput = () => { p.brief.palette = palIn.value; };
  box.append(
    pgField('Project directory', folderRow, 'Specs are saved under <folder>/motion/.'),
    pgField('Creative brief', goalIn),
    pgField('Frame format', ratioRow),
    grid,
    pgField('Visual direction', styleRow),
    pgField('Color palette', palIn)
  );
  return box;
}

function motionStageScript(p) {
  const box = pgEl('div', 'mot-form');
  const targetWords = Math.round((p.brief.durationSec || 30) * 2.5);
  const words = (p.script || '').trim() ? p.script.trim().split(/\s+/).length : 0;
  const counter = pgEl('div', 'mot-script-meta');
  const countBadge = pgEl('span', 'mot-mono-pill' + (words > targetWords * 1.2 ? ' warn' : ''), words + ' / ~' + targetWords + ' words');
  counter.append(pgEl('span', 'pg-meta', 'Pace target: ~2.5 spoken words/sec for ' + (p.brief.durationSec || 30) + 's.'), countBadge);
  const area = pgEl('textarea', 'pg-input mot-area-tall');
  area.placeholder = '[00:00–00:03] Hook\n...\n\n[00:03–00:10] Setup\n...\n\n[00:10–00:24] Core beat\n...\n\n[00:24–00:30] Closing\n...';
  area.value = p.script || '';
  area.oninput = () => {
    p.script = area.value;
    const w = p.script.trim() ? p.script.trim().split(/\s+/).length : 0;
    countBadge.textContent = w + ' / ~' + targetWords + ' words';
  };
  const acts = pgEl('div', 'pg-actions');
  acts.append(pgButton('Draft script with agent', 'primary small', () => MOTION_PAGE.runStage('script', 'Write a timed script based on the brief.'), 'zap'));
  box.append(counter, area, acts);
  return box;
}

function motionStageStoryboard(p) {
  const box = pgEl('div', 'mot-form');
  const bar = pgEl('div', 'mot-sb-bar');
  const total = motionTotalSec(p.scenes);
  const totalFrames = Math.round(total * (p.brief.fps || 30));
  bar.append(
    pgEl('span', 'mot-mono-pill', p.scenes.length + ' shots · ' + total.toFixed(1) + 's · ' + totalFrames + 'f'),
    pgButton('Promo', 'ghost small', () => { p.scenes = MOTION_TPL_PROMO.map(s => ({ ...s })); MOTION_PAGE.renderStudio(); }),
    pgButton('Explainer', 'ghost small', () => { p.scenes = MOTION_TPL_EXPLAINER.map(s => ({ ...s })); MOTION_PAGE.renderStudio(); }),
    pgButton('Voxel', 'ghost small', () => { p.scenes = MOTION_TPL_VOXEL.map(s => ({ ...s })); MOTION_PAGE.renderStudio(); }),
    pgButton(MOTION_PAGE.showJson ? 'Shot cards' : 'JSON', 'secondary small', () => { MOTION_PAGE.showJson = !MOTION_PAGE.showJson; MOTION_PAGE.renderStudio(); }),
    pgButton('Add shot', 'primary small', () => {
      p.scenes.push({ id: 'scene_' + (p.scenes.length + 1), title: 'Shot ' + (p.scenes.length + 1), durationSec: 4, component: 'CustomScene', camera: 'Static', visual: '', narration: '', caption: '', transition: 'crossfade' });
      MOTION_PAGE.renderStudio();
    }, 'plus')
  );
  box.append(bar);

  if (MOTION_PAGE.showJson) {
    box.append(pgEl('pre', 'pg-detail mot-json', JSON.stringify({
      project: p.name, engine: p.engine, fps: p.brief.fps, ratio: p.brief.ratio, durationInFrames: totalFrames, scenes: p.scenes
    }, null, 2)));
    return box;
  }
  if (!p.scenes.length) {
    box.append(pgEmpty('No shots in storyboard', 'Load Promo, Explainer, or Voxel above, or add a shot manually.', 'film'));
    return box;
  }
  const list = pgEl('div', 'mot-scenes');
  p.scenes.forEach((s, idx) => list.append(motionSceneCard(p, s, idx)));
  box.append(list);
  return box;
}

function motionSceneCard(p, s, idx) {
  const card = pgEl('div', 'mot-scene');
  const fps = p.brief.fps || 30;
  const rail = pgEl('div', 'mot-scene-idx');
  const num = pgEl('span', 'mot-shot-num', String(idx + 1).padStart(2, '0'));
  const fBadge = pgEl('span', 'mot-shot-frames', Math.round((Number(s.durationSec) || 0) * fps) + 'f');
  rail.append(num, fBadge);

  const content = pgEl('div', 'mot-scene-body');
  const top = pgEl('div', 'mot-scene-top');
  const titleIn = pgInput('text', 'Shot title', s.title);
  titleIn.oninput = () => { s.title = titleIn.value; };
  const durIn = pgInput('number', '4', s.durationSec);
  durIn.min = 0.5;
  durIn.step = 0.5;
  durIn.classList.add('mot-dur');
  durIn.oninput = () => { s.durationSec = Number(durIn.value) || 1; fBadge.textContent = Math.round(s.durationSec * fps) + 'f'; };
  const up = pgButton('↑', 'ghost small', () => { if (idx > 0) { [p.scenes[idx - 1], p.scenes[idx]] = [p.scenes[idx], p.scenes[idx - 1]]; MOTION_PAGE.renderStudio(); } });
  const down = pgButton('↓', 'ghost small', () => { if (idx < p.scenes.length - 1) { [p.scenes[idx + 1], p.scenes[idx]] = [p.scenes[idx], p.scenes[idx + 1]]; MOTION_PAGE.renderStudio(); } });
  const del = pgIconButton('trash', 'Delete shot', () => { p.scenes.splice(idx, 1); MOTION_PAGE.renderStudio(); }, 'danger');
  top.append(titleIn, durIn, pgEl('span', 'pg-meta', 's'), up, down, del);

  const g1 = pgEl('div', 'mot-scene-grid');
  const compIn = pgInput('text', 'Component', s.component);
  compIn.oninput = () => { s.component = compIn.value; };
  const camIn = pgInput('text', 'Camera move', s.camera);
  camIn.oninput = () => { s.camera = camIn.value; };
  const transSel = pgEl('select', 'pg-input');
  MOTION_TRANSITIONS.forEach(tr => transSel.append(Object.assign(pgEl('option', '', tr), { value: tr, selected: (s.transition || 'crossfade') === tr })));
  transSel.onchange = () => { s.transition = transSel.value; };
  g1.append(compIn, camIn, transSel);

  const visIn = pgInput('text', 'Visual composition & motion action', s.visual);
  visIn.oninput = () => { s.visual = visIn.value; };
  const g2 = pgEl('div', 'wf-step-grid');
  const voIn = pgInput('text', 'Voiceover line', s.narration);
  voIn.oninput = () => { s.narration = voIn.value; };
  const capIn = pgInput('text', 'On-screen caption', s.caption);
  capIn.oninput = () => { s.caption = capIn.value; };
  g2.append(voIn, capIn);

  content.append(top, g1, visIn, g2);
  card.append(rail, content);
  return card;
}

function motionStageAudio(p) {
  const box = pgEl('div', 'mot-form');
  const voIn = pgInput('text', 'Kokoro TTS / Edge-TTS / Recorded audio', p.audio.voiceover || '');
  voIn.oninput = () => { p.audio.voiceover = voIn.value; };
  const musIn = pgInput('text', 'Ambient pulse / upbeat synth / HeartMuLa prompt', p.audio.music || '');
  musIn.oninput = () => { p.audio.music = musIn.value; };
  const beatIn = pgInput('text', 'e.g. Cuts at 00:03, 00:12, 00:24', p.audio.beatSync || '');
  beatIn.oninput = () => { p.audio.beatSync = beatIn.value; };
  const subToggle = pgToggle('Word-level captions', 'Align caption timing with whisper.cpp timestamps.', checked => { p.audio.subtitles = checked; });
  subToggle.input.checked = Boolean(p.audio.subtitles);
  box.append(pgField('Voiceover source', voIn), pgField('Music & SFX cues', musIn), pgField('Beat markers', beatIn), subToggle.row);
  return box;
}

function motionStageBuild(p) {
  const eng = MOTION_ENGINE_MAP[p.engine] || MOTION_ENGINES[0];
  const box = pgEl('div', 'mot-form');
  const acts = pgEl('div', 'pg-actions');
  acts.append(
    pgButton('Write spec files', 'secondary small', () => send({ op: 'motionScaffold', project: p }), 'note'),
    pgButton('Build with agent', 'primary small', () => MOTION_PAGE.runStage('build', 'Scaffold and implement the full animation project strictly following motion/storyboard.json.'), 'zap'),
    pgButton('Open in IDE', 'ghost small', () => MOTION_PAGE.openIde(), 'terminal')
  );
  box.append(
    pgEl('p', 'pg-card-desc', 'Writes brief.json, script.md, and storyboard.json to <folder>/motion/ before code generation.'),
    acts,
    pgField('Engine command reference', pgEl('pre', 'pg-detail mot-cli', eng.cli))
  );
  return box;
}

function motionStageRender(p) {
  const box = pgEl('div', 'mot-form');
  const qual = pgEl('div', 'mot-chips');
  ['draft', 'standard', 'high'].forEach(q => {
    const b = pgEl('button', 'mot-chip' + ((p.quality || 'draft') === q ? ' on' : ''), q === 'draft' ? 'Draft · fast' : (q === 'standard' ? 'Standard' : 'High · final'));
    b.type = 'button';
    b.onclick = () => { p.quality = q; MOTION_PAGE.renderStudio(); };
    qual.append(b);
  });
  const cli = MOTION_PAGE.toolchain?.cli || {};
  const checks = pgEl('div', 'mot-checks');
  [
    ['ffmpeg', Boolean(cli.ffmpeg)],
    ['node', Boolean(cli.node)],
    ['folder set', Boolean(p.folder?.trim())],
    ['storyboard ready', (p.scenes?.length || 0) > 0]
  ].forEach(([lbl, ok]) => {
    const r = pgEl('span', 'mot-tc-item' + (ok ? ' ok' : ''));
    r.innerHTML = '<i class="mot-dot' + (ok ? ' ok' : '') + '"></i>';
    r.append(pgEl('span', '', lbl));
    checks.append(r);
  });
  const acts = pgEl('div', 'pg-actions');
  acts.append(
    pgButton('Validate & draft render', 'secondary small', () => MOTION_PAGE.runStage('render', 'Run lint/typecheck, render a fast draft preview, fix any errors, and stop preview workers.'), 'play'),
    pgButton('Render final MP4', 'primary small', () => MOTION_PAGE.runStage('render', 'Render final quality=' + (p.quality || 'draft') + ' MP4 with concurrency=1 and verify output metadata with ffprobe.'), 'download')
  );
  box.append(pgField('Quality preset', qual), pgField('Pre-flight checks', checks), acts);
  return box;
}

function motionBuildRightChat(p) {
  const eng = MOTION_ENGINE_MAP[p.engine] || MOTION_ENGINES[0];
  const stage = MOTION_STAGES.find(s => s.id === p.stage) || MOTION_STAGES[0];
  const side = pgEl('aside', 'mot-chat');
  side.style.setProperty('--eng-accent', eng.accent || 'var(--acc)');

  const head = pgEl('div', 'mot-chat-head');
  head.append(pgEl('b', '', 'Director'), pgEl('span', 'mot-mono-pill', stage.short));

  const skills = pgEl('div', 'mot-skills');
  eng.skills.forEach(s => skills.append(pgEl('span', 'mot-skill-tag', s)));

  const qp = pgEl('div', 'mot-qp');
  (MOTION_QUICK_PROMPTS[p.stage] || []).forEach(text => {
    const b = pgEl('button', 'mot-qp-btn', text);
    b.type = 'button';
    b.onclick = () => { area.value = text; MOTION_PAGE.chatDraft = text; };
    qp.append(b);
  });

  const area = pgEl('textarea', 'pg-input mot-chat-in');
  area.placeholder = 'Direct the agent for ' + stage.label.toLowerCase() + '…';
  area.value = MOTION_PAGE.chatDraft || '';
  area.oninput = () => { MOTION_PAGE.chatDraft = area.value; };

  const sendBtn = pgButton('Run stage', 'primary', () => MOTION_PAGE.runStage(p.stage, area.value), 'send');
  const nextBtn = pgButton(p.stage === 'render' ? 'Save project' : 'Next stage →', 'ghost small', () => {
    if (p.stage === 'render') MOTION_PAGE.save();
    else MOTION_PAGE.nextStage();
  });
  side.append(
    head,
    pgEl('div', 'mot-chat-ctx', p.brief.ratio + ' · ' + (p.brief.durationSec || 30) + 's · ' + (p.brief.fps || 30) + 'fps'),
    pgEl('div', 'mot-rail-lbl', 'Attached skills'),
    skills,
    pgEl('div', 'mot-rail-lbl', 'Prompts'),
    qp,
    area,
    sendBtn,
    nextBtn
  );
  return side;
}

function motionSyncEnvDots() {
  const host = MOTION_PAGE.body?.querySelector('.mot-tc-list');
  if (!host) return;
  const cli = MOTION_PAGE.toolchain?.cli || {};
  const mcps = MOTION_PAGE.toolchain?.mcps || {};
  host.replaceChildren(...[['node', cli.node], ['ffmpeg', cli.ffmpeg], ['manim', cli.manim], ['whisper', cli.whisper], ['remotion MCP', mcps.remotion], ['ffmpeg MCP', mcps.ffmpeg]].map(([lbl, ok]) => {
    const r = pgEl('span', 'mot-tc-item' + (ok ? ' ok' : ''));
    r.innerHTML = '<i class="mot-dot' + (ok ? ' ok' : '') + '"></i>';
    r.append(pgEl('span', '', lbl));
    return r;
  }));
}

window.motionRender = payload => {
  if (!payload) return;
  if (Array.isArray(payload.projects)) MOTION_PAGE.projects = payload.projects;
  if (payload.toolchain) MOTION_PAGE.toolchain = payload.toolchain;
  if (payload.error) pgToast(payload.error, 'danger');
  else if (payload.notice) pgToast(payload.notice, 'ok');
  if (payload.launchedId) {
    window.plPane('agent');
    return;
  }
  if (MOTION_PAGE.active) {
    if (!MOTION_PAGE.active.id && Array.isArray(payload.projects) && payload.projects[0]?.name === MOTION_PAGE.active.name) {
      MOTION_PAGE.active.id = payload.projects[0].id;
    }
    if (MOTION_PAGE.body?.querySelector('.mot-studio')) {
      motionSyncEnvDots();
      return;
    }
  }
  MOTION_PAGE.render();
};

window.motionFolderPicked = payload => {
  if (payload?.path && MOTION_PAGE.active) {
    MOTION_PAGE.active.folder = payload.path;
    const inp = MOTION_PAGE.body?.querySelector('.mot-form .pg-inline-row .pg-input');
    if (inp) inp.value = payload.path;
    else MOTION_PAGE.renderStudio();
  }
};

pgRegister(MOTION_PAGE);
