const PROMPT_RESET_HEIGHT = '';
const PROMPT_MAX_HEIGHT = 200;

function clearAttachment() {
  attached = null;
  document.getElementById('thumb').innerHTML = '';
}

function submitPrompt(choice) {
  const ta = document.getElementById('prompt');
  const text = typeof choice === 'string' ? choice : ta.value.trim();
  if (window.agentApprovalPending()) { document.getElementById('apprDeny').focus(); return; }
  if (!text && (!attached || pendingQuestionId !== null)) return;
  if (!attached && runSlashCommand(text)) return;
  rememberSentPrompt(text);
  stepGroup = null;
  const hp = document.getElementById('histPanel');
  if (hp) hp.style.display = 'none';
  outgoingImage = pendingQuestionId === null ? attached : null;
  send({
    op: 'agentChat',
    questionId: pendingQuestionId,
    text: text,
    model: chosenModel || '',
    image: attached || ''
  });
  ta.value = '';
  ta.style.height = PROMPT_RESET_HEIGHT;
  clearAttachment();
}

function showAttachment(dataUrl) {
  attached = dataUrl;
  const strip = document.getElementById('thumb');
  strip.innerHTML = '';
  const img = document.createElement('img');
  img.src = attached;
  strip.appendChild(img);
}

document.getElementById('attach').onclick = () => document.getElementById('file').click();
document.getElementById('file').onchange = e => {
  const f = e.target.files && e.target.files[0];
  if (!f) return;
  const r = new FileReader();
  r.onload = () => showAttachment(String(r.result));
  r.readAsDataURL(f);
};

document.getElementById('send').onclick = () => submitPrompt();
document.getElementById('prompt').addEventListener('keydown', e => {
  if (e.key === 'Enter' && !e.shiftKey && !e.isComposing) { e.preventDefault(); submitPrompt(); }
});
document.getElementById('prompt').addEventListener('input', function () {
  this.style.height = 'auto';
  this.style.height = Math.min(this.scrollHeight, PROMPT_MAX_HEIGHT) + 'px';
});
