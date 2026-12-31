const APPROVAL_ARGS_INDENT = 2;
const APPROVAL_RISK_TEXT = { write: 'Mengubah data', external: 'Risiko tinggi', read: 'Baca saja' };
const APPROVAL_ALWAYS_TEXT = { external: 'Izinkan tool ini selama run', standard: 'Selalu izinkan' };
const APPROVAL_SCOPE_TEXT = {
  external: 'Hanya tool ini yang diizinkan otomatis sampai run berhenti; aksi berisiko tinggi lain tetap ditanyakan.',
  standard: 'Aksi browser diingat per situs; file, aplikasi, Python, dan MCP berlaku sampai run ini berhenti. Izin otomatis permanen ada di Pengaturan → Agen.'
};

const approvalCard = document.getElementById('approval');

document.getElementById('apprAllow').onclick = () => send({ op: 'agentAllow' });
document.getElementById('apprAlways').onclick = () => send({ op: 'agentAlways' });
document.getElementById('apprDeny').onclick = () => send({ op: 'agentDeny' });
approvalCard.addEventListener('keydown', e => {
  if (e.key === 'Escape') { e.preventDefault(); send({ op: 'agentDeny' }); }
});

function approvalSetText(id, text) {
  const node = document.getElementById(id);
  node.textContent = text || '';
  node.hidden = !text;
}

function approvalRenderSummary(summary, detail) {
  const risk = summary && summary.risk;
  approvalSetText('apprTitle', 'Izinkan ' + ((summary && summary.tool) || 'aksi ini') + '?');
  const badge = document.getElementById('apprRisk');
  badge.textContent = APPROVAL_RISK_TEXT[risk] || '';
  badge.hidden = !badge.textContent;
  badge.dataset.risk = risk || '';
  approvalSetText('apprText', detail);
  approvalSetText('apprReason', summary && summary.reason ? 'Alasan agent: ' + summary.reason : '');
}

function approvalRenderRemember(remember, risk) {
  const scope = risk === 'external' ? 'external' : 'standard';
  const always = document.getElementById('apprAlways');
  always.hidden = !remember;
  always.textContent = APPROVAL_ALWAYS_TEXT[scope];
  approvalSetText('apprScope', remember ? APPROVAL_SCOPE_TEXT[scope] : '');
}

function approvalArgValues(args) {
  if (args === null || typeof args !== 'object') return [String(args)];
  return Object.values(args).flatMap(approvalArgValues);
}

function approvalShownInDetail(value, detail) {
  return Boolean(detail) && approvalArgValues(value).every(text => detail.includes(text));
}

function approvalArgLine([key, value]) {
  if (typeof value !== 'string') return key + ': ' + JSON.stringify(value, null, APPROVAL_ARGS_INDENT);
  return key + ':' + (value.includes('\n') ? '\n' : ' ') + value;
}

function approvalArgsText(args, detail) {
  if (args === null || typeof args !== 'object') return args == null ? '' : String(args);
  return Object.entries(args)
    .filter(([, value]) => !approvalShownInDetail(value, detail))
    .map(approvalArgLine)
    .join('\n');
}

function approvalRenderArgs(args, detail) {
  const preview = document.getElementById('apprArgs');
  const text = approvalArgsText(args, detail).trim();
  preview.hidden = !text;
  preview.textContent = text;
}

window.agentApproval = function (detail, args, remember, summary) {
  const wasHidden = approvalCard.hidden;
  approvalRenderSummary(summary, detail);
  approvalRenderRemember(remember, summary && summary.risk);
  approvalRenderArgs(args, detail);
  approvalCard.hidden = false;
  if (wasHidden) document.getElementById('apprDeny').focus();
};

window.agentApprovalHide = function () { approvalCard.hidden = true; };

window.agentApprovalPending = function () { return !approvalCard.hidden; };
