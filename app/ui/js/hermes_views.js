function hhRenderGateways(state) {
  const gw = state.gateway || { webhookPort: 8799, webhookSecret: '', channels: [] };
  const platforms = state.platforms || ['telegram', 'discord', 'slack', 'whatsapp', 'imessage', 'signal', 'matrix', 'teams', 'email', 'webhook'];
  const botOpts = (state.bots?.profiles || []).map(b => '<option value="' + escHtml(b.id) + '">@' + escHtml(b.id) + '</option>').join('');
  const cards = (gw.channels || []).map(c =>
    '<div class="pg-item"><div class="pg-item-text">' +
      '<div><b>' + escHtml(c.label) + '</b> <span class="pg-badge info">' + escHtml(c.platform) + '</span> ' +
        '<span class="pg-badge ' + (c.enabled ? 'ok' : 'warn') + '">' + (c.enabled ? 'Enabled' : 'Disabled') + '</span> ' +
        '<span class="pg-badge acc">@' + escHtml(c.botProfile || 'mochi-main') + '</span></div>' +
      '<div class="pg-meta">ID: ' + escHtml(c.id) + ' · Target: ' + escHtml(c.target || '—') + (c.endpoint ? ' · ' + escHtml(c.endpoint) : '') + '</div>' +
    '</div><div class="pg-item-actions">' +
      '<button class="btn sm" data-hh-ch-test="' + escHtml(c.id) + '">Test Send</button>' +
      '<button class="btn sm" data-hh-ch-del="' + escHtml(c.id) + '">Remove</button>' +
    '</div></div>'
  ).join('');
  return '<div class="pg-card">' +
    '<div class="pg-card-head"><div class="pg-card-title">Multi-Platform Gateway (10 Channels)</div>' +
    '<div class="pg-card-desc">Telegram, Discord, Slack, WhatsApp, native macOS iMessage, Signal, Matrix, Teams, Email (Himalaya), and Webhooks.</div></div>' +
    '<form class="swe-form" id="hh-ch-form">' +
      '<div class="orc-row">' +
        '<select id="hh-ch-platform">' + platforms.map(p => '<option value="' + p + '">' + p + '</option>').join('') + '</select>' +
        '<input id="hh-ch-id" placeholder="Channel ID (e.g. tg-ops)" style="width:150px" />' +
        '<input id="hh-ch-label" placeholder="Display label" style="flex:1" />' +
        '<select id="hh-ch-bot">' + botOpts + '</select>' +
      '</div>' +
      '<div class="orc-row">' +
        '<input id="hh-ch-target" placeholder="Target (chat_id, phone/Apple ID, #room, email)" style="flex:1" />' +
        '<input id="hh-ch-endpoint" placeholder="Webhook / API Endpoint URL (blank for Telegram/iMessage)" style="flex:1" />' +
        '<input id="hh-ch-token" type="password" placeholder="Bot token / Bearer secret" style="width:190px" />' +
        '<button class="btn primary sm" type="submit">Save Channel</button>' +
      '</div>' +
    '</form>' +
    (cards || '<div class="pg-meta">No channels configured yet. Add one above to bridge MochiAgent to messaging apps.</div>') +
  '</div>' +
  '<div class="pg-card">' +
    '<div class="orc-row" style="justify-content:space-between">' +
      '<div class="pg-card-title">Inbound Webhook Trigger Server</div>' +
      '<span class="pg-badge ' + (state.webhookRunningPort ? 'ok' : 'warn') + '">' +
        (state.webhookRunningPort ? 'Listening : ' + state.webhookRunningPort : 'Stopped') + '</span>' +
    '</div>' +
    '<div class="orc-row">' +
      '<input id="hh-wh-port" type="number" value="' + escHtml(gw.webhookPort || 8799) + '" style="width:100px" />' +
      '<input id="hh-wh-secret" type="password" value="' + escHtml(gw.webhookSecret || '') + '" placeholder="Bearer / X-Webhook-Secret" style="flex:1" />' +
      '<button class="btn primary sm" id="hh-wh-start">Start Webhook Listener</button>' +
    '</div>' +
    '<div class="pg-meta">POST http://127.0.0.1:' + escHtml(state.webhookRunningPort || gw.webhookPort || 8799) + '/webhook/&lt;bot-id&gt; with Bearer token to wake any bot profile.</div>' +
  '</div>';
}

function hhRenderBots(state) {
  const bots = state.bots || { profiles: [], bus: [] };
  const mOpts = '<option value="">Auto Pool</option>' + (state.models || []).map(m => '<option value="' + escHtml(m) + '">' + escHtml(m) + '</option>').join('');
  const cOpts = '<option value="">None (Native Mochi)</option>' + (state.cliAgents || []).map(c => '<option value="' + escHtml(c) + '">CLI: ' + escHtml(c) + '</option>').join('');
  const cards = (bots.profiles || []).map(b =>
    '<div class="pg-card">' +
      '<div class="orc-row" style="justify-content:space-between">' +
        '<div><b>@' + escHtml(b.id) + '</b> (' + escHtml(b.name) + ') <span class="pg-badge info">' + escHtml(b.role) + '</span> ' +
          '<span class="pg-badge ' + (b.botMode247 ? 'ok' : 'warn') + '">' + (b.botMode247 ? '24/7 Bot Mode ON' : 'On-Demand') + '</span> ' +
          (b.cliDelegate ? '<span class="pg-badge acc">CLI: ' + escHtml(b.cliDelegate) + '</span>' : '') + '</div>' +
        '<div class="orc-row">' +
          '<button class="btn sm" data-hh-bot-persona="' + escHtml(b.id) + '">Edit SOUL/MEMORY</button>' +
          '<button class="btn sm" data-hh-bot-del="' + escHtml(b.id) + '">Delete</button>' +
        '</div>' +
      '</div>' +
      '<div class="pg-meta">Model: ' + escHtml(b.model || 'Auto') + ' · Channels: ' + escHtml((b.channels || []).join(', ') || 'none') + '</div>' +
      hhRoutines(b, state) +
    '</div>'
  ).join('');
  const feed = (bots.bus || []).slice().reverse().slice(0, 30).map(m =>
    '<div class="orc-msg"><div class="orc-msg-head"><b>@' + escHtml(m.fromBot) + '</b>' +
      (m.toBots?.length ? '<span class="pg-badge acc">→ ' + escHtml(m.toBots.map(x => '@' + x).join(' ')) + '</span>' : '') +
    '</div><pre class="orc-pre">' + escHtml(m.body) + '</pre></div>'
  ).join('');
  return '<div class="pg-card">' +
    '<div class="pg-card-title">Multi-Bot Profiles (Lock-Isolated + 24/7 Bot Mode + CLI Delegates)</div>' +
    '<form class="swe-form" id="hh-bot-form"><div class="orc-row">' +
      '<input id="hh-b-id" placeholder="bot id (e.g. pikoo)" style="width:130px" />' +
      '<input id="hh-b-name" placeholder="Display Name" style="width:140px" />' +
      '<input id="hh-b-role" placeholder="Role (ops/coder/research)" style="width:150px" />' +
      '<select id="hh-b-model">' + mOpts + '</select>' +
      '<select id="hh-b-cli">' + cOpts + '</select>' +
    '</div><div class="orc-row">' +
      '<input id="hh-b-ch" placeholder="Assigned channels (comma-separated, e.g. telegram,imessage)" style="flex:1" />' +
      '<label class="orc-row pg-meta"><input id="hh-b-247" type="checkbox" style="width:auto" /> 24/7 Bot Mode</label>' +
      '<button class="btn primary sm" type="submit">Save Bot Profile</button>' +
    '</div></form>' +
  '</div>' + cards +
  '<div class="pg-card">' +
    '<div class="pg-card-title">Inter-Bot Message Bus (@bot-id wakes bot with its SOUL.md + MEMORY.md)</div>' +
    '<div class="orc-board">' + (feed || '<div class="pg-meta">No bot-to-bot messages yet.</div>') + '</div>' +
    '<form class="orc-row" id="hh-bus-form">' +
      '<input id="hh-bus-msg" style="flex:1" placeholder="@mochi-main summarize today tasks and ping @pikoo..." />' +
      '<button class="btn primary sm" type="submit">Send on Bus</button>' +
    '</form>' +
  '</div>';
}

function hhRenderMemory(state) {
  const m = state.mem || { hits: [], stats: null, honcho: { backend: 'sqlite_fts5' }, honchoHasKey: false };
  const h = m.honcho || {};
  const hitsHtml = (m.hits || []).map(x =>
    '<div class="pg-item"><div class="pg-item-text">' +
      '<div><b>' + escHtml(x.title) + '</b> <span class="pg-badge info">' + escHtml(x.kind) + '</span> ' +
        '<span class="pg-badge acc">@' + escHtml(x.profile) + '</span></div>' +
      '<div class="pg-meta">' + escHtml(x.content) + '</div>' +
    '</div></div>'
  ).join('');
  return '<div class="pg-card">' +
    '<div class="orc-row" style="justify-content:space-between">' +
      '<div class="pg-card-title">SQLite + FTS5 (state.db) Full-Text Memory</div>' +
      (m.stats ? '<span class="pg-badge ok">' + m.stats.memories + ' memories · ' + m.stats.messages + ' msgs · ' + m.stats.sessions + ' sessions</span>' : '') +
    '</div>' +
    '<div class="orc-row">' +
      '<input id="hh-fts-q" value="' + escHtml(state.ftsQuery) + '" placeholder="BM25 full-text search across state.db..." style="flex:1" />' +
      '<button class="btn primary sm" id="hh-fts-search">Search FTS5</button>' +
    '</div>' +
    '<form class="orc-row" id="hh-fts-add">' +
      '<input id="hh-fts-title" placeholder="Title" style="width:160px" />' +
      '<input id="hh-fts-body" placeholder="Store curated memory into SQLite FTS5 (+ Honcho if enabled)..." style="flex:1" />' +
      '<button class="btn sm" type="submit">+ Store</button>' +
    '</form>' +
    (hitsHtml || '<div class="pg-meta">No entries yet.</div>') +
  '</div>' +
  '<div class="pg-card">' +
    '<div class="pg-card-title">Pluggable Memory Backend (SQLite+FTS5 / Obsidian / Honcho)</div>' +
    '<form class="swe-form" id="hh-honcho-form"><div class="orc-row">' +
      '<select id="hh-h-backend">' +
        ['sqlite_fts5', 'obsidian', 'honcho'].map(b => '<option value="' + b + '"' + (h.backend === b ? ' selected' : '') + '>' + b + '</option>').join('') +
      '</select>' +
      '<input id="hh-h-url" value="' + escHtml(h.baseUrl || 'https://api.honcho.dev/v2') + '" placeholder="Honcho API Base URL" style="flex:1" />' +
      '<label class="orc-row pg-meta"><input id="hh-h-en" type="checkbox"' + (h.enabled ? ' checked' : '') + ' style="width:auto" /> Enable Honcho Sync</label>' +
    '</div><div class="orc-row">' +
      '<input id="hh-h-ws" value="' + escHtml(h.workspaceId || 'mochi-default') + '" placeholder="Workspace ID" style="width:150px" />' +
      '<input id="hh-h-peer" value="' + escHtml(h.peerId || 'obiesan') + '" placeholder="Peer ID" style="width:130px" />' +
      '<input id="hh-h-key" type="password" placeholder="' + (m.honchoHasKey ? '•••••••• (saved)' : 'Honcho API Key') + '" style="flex:1" />' +
      '<button class="btn primary sm" type="submit">Save Backend</button>' +
    '</div></form>' +
  '</div>';
}

function hhRenderPersona(state) {
  const p = state.mem?.persona || { profile: state.activeProfile, soul: '', memory: '', user: '' };
  const opts = (state.bots?.profiles || [{ id: 'mochi-main' }]).map(b =>
    '<option value="' + escHtml(b.id) + '"' + (b.id === p.profile ? ' selected' : '') + '>@' + escHtml(b.id) + '</option>'
  ).join('');
  return '<div class="pg-card">' +
    '<div class="orc-row" style="justify-content:space-between">' +
      '<div class="pg-card-title">Persona Core Files (SOUL.md / MEMORY.md / USER.md)</div>' +
      '<div class="orc-row"><select id="hh-p-select">' + opts + '</select>' +
        '<button class="btn primary sm" id="hh-p-save">Save All 3 Files</button></div>' +
    '</div>' +
    '<div class="pg-section">SOUL.md (Identity & Behavior)</div><textarea class="orc-ta" id="hh-p-soul">' + escHtml(p.soul) + '</textarea>' +
    '<div class="pg-section">MEMORY.md (Long-Term Curated Memory)</div><textarea class="orc-ta" id="hh-p-mem">' + escHtml(p.memory) + '</textarea>' +
    '<div class="pg-section">USER.md (User Profile & Preferences)</div><textarea class="orc-ta" id="hh-p-user">' + escHtml(p.user) + '</textarea>' +
  '</div>';
}

function hhRoutines(bot, state) {
  const draft = state.routineDrafts.get(bot.id) || {};
  const zone = Intl.DateTimeFormat().resolvedOptions().timeZone;
  const when = seconds => seconds ? new Date(seconds * 1000).toLocaleString() : '—';
  const channels = (state.gateway?.channels || []).filter(c => c.enabled);
  const missing = draft.targetChannel && !channels.some(c => c.id === draft.targetChannel);
  const rows = (bot.routines || []).map(rt => {
    const running = rt.lastStatus === 'Running';
    const status = rt.lastStatus || 'Never run';
    const color = running ? 'info' : status === 'Completed' ? 'ok' : rt.lastStatus ? 'danger' : '';
    const next = state.stopped ? 'E-Stop active' : !rt.enabled ? 'Paused' :
      !bot.botMode247 ? 'On demand' : when(rt.nextRunAt);
    return `<div class="hh-routine" data-rt-id="${escHtml(rt.id)}">
      <div class="orc-row"><strong>${escHtml(rt.name)}</strong>
        <span class="pg-badge ${color}">${escHtml(status)}</span></div>
      <div class="pg-meta">${escHtml(rt.cronExpr)} · ${escHtml(rt.targetChannel || 'Bot bus only')} · Next ${escHtml(next)}</div>
      <div class="pg-meta">Last attempt ${when(rt.lastRunAt)} · Last success ${when(rt.lastSuccessAt)}</div>
      <div class="orc-row">
        <button class="btn sm" data-rt-action="run" ${state.stopped || running ? 'disabled' : ''}>Run now</button>
        <button class="btn sm" data-rt-action="toggle">${rt.enabled ? 'Pause' : 'Resume'}</button>
        <button class="btn sm" data-rt-action="edit">Edit</button>
        <button class="btn sm" data-rt-action="delete">Delete</button>
      </div>
    </div>`;
  }).join('');
  return `<section class="hh-routines" data-rt-bot="${escHtml(bot.id)}">
    <div class="orc-row"><strong>Routines</strong><span class="pg-meta">${escHtml(zone)}</span></div>
    ${rows}
    <form class="hh-schedule orc-row">
      <label>Name<input required name="name" value="${escHtml(draft.name)}" placeholder="Morning report"></label>
      <label>Schedule<input required name="cronExpr" value="${escHtml(draft.cronExpr)}" placeholder="daily:07:30 or every:30m"></label>
      <label>Send to<select name="targetChannel">
        <option value="">Bot bus only</option>
        ${missing ? `<option selected value="${escHtml(draft.targetChannel)}">Unavailable · choose another</option>` : ''}
        ${channels.map(c => `<option value="${escHtml(c.id)}" ${draft.targetChannel === c.id ? 'selected' : ''}>${escHtml(c.label || c.id)} · ${escHtml(c.id)}</option>`).join('')}
      </select></label>
      <label class="hh-prompt">Prompt<textarea name="prompt" rows="2" required placeholder="What should this bot do?">${escHtml(draft.prompt)}</textarea></label>
      <div class="orc-row"><button class="btn primary sm">${draft.id ? 'Save changes' : 'Add routine'}</button>
        ${draft.id ? '<button type="button" class="btn sm" data-rt-cancel>Cancel</button>' : ''}
        <span class="pg-meta">Minimum interval 30 seconds · ${bot.botMode247 ? 'Local time' : 'Enable 24/7 for automatic runs'}</span>
      </div>
    </form>
  </section>`;
}
