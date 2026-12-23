function welcomeHtml() {
  return '<div class="ag-welcome" id="agentWelcome">' +
    '<div class="ag-hero"><h3>Mau dikerjakan apa?</h3>' +
    '<p>Beri tugas, agen menyusun langkah dan mengerjakannya langsung di tab aktif.</p></div>' +
    setupCardHtml() +
    suggestionChipsHtml() +
    '<div class="ag-recents" id="recentChats" hidden>' +
      '<div class="ag-rec-title">5 chat terakhir</div>' +
      '<div id="recentChatsList" class="ag-rec-list"></div>' +
    '</div>' +
  '</div>';
}

let attached = null;
let outgoingImage = null;
let stepGroup = null;
let pendingQuestionId = null;

window.plPane = function (name) {
  const target = 'pane-' + name;
  document.querySelectorAll('.pane').forEach(function (p) {
    p.hidden = p.id !== target;
  });
};

function hideWelcome() {
  const welcome = document.getElementById('agentWelcome');
  if (welcome) welcome.hidden = true;
}

function scrollChatToEnd() {
  const chat = document.getElementById('chat');
  if (chat) chat.scrollTop = chat.scrollHeight;
}

function bubble(kind, text, img) {
  hideWelcome();
  const chat = document.getElementById('chat');
  const d = document.createElement('div');
  const useMd = (kind === 'bot' || kind === 'question') && Boolean(text);
  d.className = 'msg ' + kind + (useMd ? ' md-rendered' : '');
  if (img) { const i = document.createElement('img'); i.src = img; d.appendChild(i); }
  if (text) {
    if (useMd) {
      d.insertAdjacentHTML('beforeend', renderAgentMarkdown(text));
    } else {
      d.appendChild(document.createTextNode(text));
    }
  }
  chat.appendChild(d);
  chat.scrollTop = chat.scrollHeight;
  return d;
}

function resetWelcomeView() {
  const chat = document.getElementById('chat');
  if (!chat) return;
  chat.innerHTML = welcomeHtml();
  setupCardSync(window.__models);
}

function removeLiveLine() {
  if (!stepGroup) return;
  const live = stepGroup.querySelector('.sline.live');
  if (live) live.remove();
}

window.agentPin = function (line) { bubble('sys', line); };
resetWelcomeView();
