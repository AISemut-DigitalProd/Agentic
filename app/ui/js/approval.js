document.getElementById('apprAllow').onclick = () => send({ op: 'agentAllow' });
document.getElementById('apprAlways').onclick = () => send({ op: 'agentAlways' });
document.getElementById('apprDeny').onclick = () => send({ op: 'agentDeny' });

const APPROVAL_ARGS_INDENT = 2;

window.agentApproval = function (detail, args, remember) {
  document.getElementById('apprAlways').hidden = !remember;
  document.getElementById('apprScope').hidden = !remember;
  document.getElementById('apprText').textContent = 'Waiting for permission: ' + detail;
  const preview = document.getElementById('apprArgs');
  preview.hidden = args == null;
  preview.textContent = args == null ? '' : JSON.stringify(args, null, APPROVAL_ARGS_INDENT);
  document.getElementById('approval').hidden = false;
};

window.agentApprovalHide = function () { document.getElementById('approval').hidden = true; };
