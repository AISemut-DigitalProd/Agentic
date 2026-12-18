function welcomeHtml() {
  return '<div class="ag-welcome" id="agentWelcome">' +
    '<div class="ag-hero"><h3>AISemut_Agentic</h3>' +
    '<p>Give a task — the agent plans milestones and works directly in the active tab.</p></div>' +
    suggestionChipsHtml() +
    '<div class="ag-recents" id="recentChats" hidden>' +
      '<div class="ag-rec-title">Last 5 chats</div>' +
      '<div id="recentChatsList" style="display:flex;flex-direction:column;gap:5px"></div>' +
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
  if (chat) chat.innerHTML = welcomeHtml();
}

function removeLiveLine() {
  if (!stepGroup) return;
  const live = stepGroup.querySelector('.sline.live');
  if (live) live.remove();
}

window.agentPin = function (line) { bubble('sys', line); };
resetWelcomeView();
