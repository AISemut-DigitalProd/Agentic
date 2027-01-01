const HH_TABS = [
  { id: 'gateways', label: 'Multi-Platform Gateway' },
  { id: 'bots', label: 'Multi-Bot & 24/7 Bus' },
  { id: 'memory', label: 'SQLite FTS5 & Honcho' },
  { id: 'persona', label: 'SOUL / MEMORY / USER' }
];

const hhState = {
  tab: 'gateways', platforms: [], gateway: null, webhookRunningPort: null,
  bots: { profiles: [], bus: [] }, models: [], cliAgents: [],
  activeProfile: 'mochi-main', ftsQuery: '', mem: null, notice: '', error: ''
};

const HERMES_HUB_PAGE = {
  name: 'hermes_hub',
  group: 'automation',
  icon: 'zap',
  title: 'Bot & Gateway Hub',
  description: '10-platform Messaging Gateway, Webhooks, Multi-Bot 24/7 Profiles, Inter-Bot Bus, SQLite+FTS5, Honcho, and SOUL/MEMORY/USER.',
  setup(view) {
    this.badge = pgEl('span', 'pg-badge acc', '10 Platforms');
    view.actions.append(this.badge, pgButton('Refresh', 'secondary small', () => this.open(), 'refresh'));
    this.tabs = pgTabs(HH_TABS, id => {
      hhState.tab = id;
      if (id === 'memory' || id === 'persona') {
        send({ op: 'hermesMemoryLoad', profile: hhState.activeProfile, query: hhState.ftsQuery });
      }
      hhRender();
    });
    const bar = pgEl('div', 'sm-tabs-bar');
    bar.append(this.tabs.bar);
    this.noticeBox = pgEl('div', 'orc-row');
    this.host = pgEl('div', 'pg-stack-list');
    const wrap = pgEl('div', 'pg-stack-list');
    wrap.append(bar, this.noticeBox, this.host);
    view.body.append(wrap);
    this.tabs.select(hhState.tab);
  },
  open() {
    send({ op: 'hermesHubPage' });
    send({ op: 'hermesMemoryLoad', profile: hhState.activeProfile, query: hhState.ftsQuery });
  }
};

function hhRender() {
  const host = HERMES_HUB_PAGE.host;
  if (!host) return;
  const chCount = (hhState.gateway?.channels || []).length;
  const botCount = (hhState.bots?.profiles || []).length;
  if (HERMES_HUB_PAGE.badge) HERMES_HUB_PAGE.badge.textContent = chCount + ' channels · ' + botCount + ' bots';
  HERMES_HUB_PAGE.noticeBox.innerHTML = hhState.error
    ? '<span class="pg-badge danger">' + escHtml(hhState.error) + '</span>'
    : hhState.notice ? '<span class="pg-badge ok">' + escHtml(hhState.notice) + '</span>' : '';

  if (hhState.tab === 'gateways') host.innerHTML = hhRenderGateways(hhState);
  else if (hhState.tab === 'bots') host.innerHTML = hhRenderBots(hhState);
  else if (hhState.tab === 'memory') host.innerHTML = hhRenderMemory(hhState);
  else host.innerHTML = hhRenderPersona(hhState);
  hhWire(host);
}

function hhWire(host) {
  host.querySelector('#hh-ch-form')?.addEventListener('submit', ev => {
    ev.preventDefault();
    send({
      op: 'hermesChannelSave',
      platform: host.querySelector('#hh-ch-platform')?.value,
      id: host.querySelector('#hh-ch-id')?.value.trim(),
      label: host.querySelector('#hh-ch-label')?.value.trim(),
      botProfile: host.querySelector('#hh-ch-bot')?.value,
      target: host.querySelector('#hh-ch-target')?.value.trim(),
      endpoint: host.querySelector('#hh-ch-endpoint')?.value.trim(),
      token: host.querySelector('#hh-ch-token')?.value.trim(),
      enabled: true
    });
  });
  host.querySelectorAll('[data-hh-ch-test]').forEach(b => b.addEventListener('click', () => {
    send({ op: 'hermesChannelTest', id: b.dataset.hhChTest, message: 'MochiAgent Gateway ping OK!' });
  }));
  host.querySelectorAll('[data-hh-ch-del]').forEach(b => b.addEventListener('click', () => {
    send({ op: 'hermesChannelDelete', id: b.dataset.hhChDel });
  }));
  host.querySelector('#hh-wh-start')?.addEventListener('click', () => {
    send({
      op: 'hermesWebhookStart',
      port: Number(host.querySelector('#hh-wh-port')?.value) || 8799,
      secret: host.querySelector('#hh-wh-secret')?.value.trim() || ''
    });
  });

  host.querySelector('#hh-bot-form')?.addEventListener('submit', ev => {
    ev.preventDefault();
    send({
      op: 'hermesBotSave',
      id: host.querySelector('#hh-b-id')?.value.trim(),
      name: host.querySelector('#hh-b-name')?.value.trim(),
      role: host.querySelector('#hh-b-role')?.value.trim(),
      model: host.querySelector('#hh-b-model')?.value,
      cliDelegate: host.querySelector('#hh-b-cli')?.value,
      channels: host.querySelector('#hh-b-ch')?.value.trim(),
      botMode247: !!host.querySelector('#hh-b-247')?.checked
    });
  });
  host.querySelectorAll('[data-hh-bot-del]').forEach(b => b.addEventListener('click', () => {
    send({ op: 'hermesBotDelete', id: b.dataset.hhBotDel });
  }));
  host.querySelectorAll('[data-hh-bot-persona]').forEach(b => b.addEventListener('click', () => {
    hhState.activeProfile = b.dataset.hhBotPersona;
    hhState.tab = 'persona';
    HERMES_HUB_PAGE.tabs.select('persona');
    send({ op: 'hermesMemoryLoad', profile: hhState.activeProfile, query: '' });
  }));
  host.querySelectorAll('[data-rt-add]').forEach(b => b.addEventListener('click', () => {
    const id = b.dataset.rtAdd;
    send({
      op: 'hermesRoutineAdd',
      botId: id,
      name: host.querySelector('[data-rt-name="' + id + '"]')?.value.trim(),
      cronExpr: host.querySelector('[data-rt-cron="' + id + '"]')?.value.trim(),
      prompt: host.querySelector('[data-rt-prompt="' + id + '"]')?.value.trim()
    });
  }));
  host.querySelectorAll('[data-rt-run]').forEach(b => b.addEventListener('click', () => {
    const [botId, routineId] = (b.dataset.rtRun || '').split(':');
    send({ op: 'hermesRoutineRunNow', botId, routineId });
  }));
  host.querySelector('#hh-bus-form')?.addEventListener('submit', ev => {
    ev.preventDefault();
    const inp = host.querySelector('#hh-bus-msg');
    const message = inp?.value.trim() || '';
    if (!message) return;
    inp.value = '';
    send({ op: 'hermesBotPost', from: 'coordinator', message });
  });

  host.querySelector('#hh-fts-search')?.addEventListener('click', () => {
    hhState.ftsQuery = host.querySelector('#hh-fts-q')?.value.trim() || '';
    send({ op: 'hermesMemoryLoad', profile: hhState.activeProfile, query: hhState.ftsQuery });
  });
  host.querySelector('#hh-fts-add')?.addEventListener('submit', ev => {
    ev.preventDefault();
    send({
      op: 'hermesFtsInsert',
      profile: hhState.activeProfile,
      kind: 'memory',
      title: host.querySelector('#hh-fts-title')?.value.trim() || 'Note',
      content: host.querySelector('#hh-fts-body')?.value.trim() || ''
    });
  });
  host.querySelector('#hh-honcho-form')?.addEventListener('submit', ev => {
    ev.preventDefault();
    send({
      op: 'hermesHonchoSave',
      profile: hhState.activeProfile,
      backend: host.querySelector('#hh-h-backend')?.value,
      baseUrl: host.querySelector('#hh-h-url')?.value.trim(),
      enabled: !!host.querySelector('#hh-h-en')?.checked,
      workspaceId: host.querySelector('#hh-h-ws')?.value.trim(),
      peerId: host.querySelector('#hh-h-peer')?.value.trim(),
      apiKey: host.querySelector('#hh-h-key')?.value.trim()
    });
  });
  host.querySelector('#hh-p-select')?.addEventListener('change', ev => {
    hhState.activeProfile = ev.target.value;
    send({ op: 'hermesMemoryLoad', profile: hhState.activeProfile, query: '' });
  });
  host.querySelector('#hh-p-save')?.addEventListener('click', () => {
    send({
      op: 'hermesPersonaSave',
      profile: hhState.activeProfile,
      soul: host.querySelector('#hh-p-soul')?.value || '',
      memory: host.querySelector('#hh-p-mem')?.value || '',
      user: host.querySelector('#hh-p-user')?.value || ''
    });
  });
}

window.hermesHubRender = p => {
  if (!p) return;
  hhState.platforms = p.platforms || hhState.platforms;
  hhState.gateway = p.gateway || hhState.gateway;
  hhState.webhookRunningPort = p.webhookRunningPort || null;
  hhState.bots = p.bots || hhState.bots;
  hhState.models = p.models || hhState.models;
  hhState.cliAgents = p.cliAgents || hhState.cliAgents;
  hhState.notice = p.notice || '';
  hhState.error = p.error || '';
  hhRender();
};

window.hermesMemoryRender = p => { if (p) { hhState.mem = p; hhRender(); } };
window.hermesMemoryNotice = p => {
  if (!p) return;
  if (p.ok) { hhState.notice = p.message || ''; hhState.error = ''; }
  else { hhState.error = p.message || ''; }
  hhRender();
};

pgRegister(HERMES_HUB_PAGE);
