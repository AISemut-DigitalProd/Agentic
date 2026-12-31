const MENTION_ITEM_CLASS = 'mention-item';

function mentionButton(box, label, insertText) {
  const b = document.createElement('button');
  b.textContent = label;
  b.className = MENTION_ITEM_CLASS;
  b.onclick = () => {
    box.hidden = true;
    const p = document.getElementById('prompt');
    p.value += insertText;
    p.focus();
  };
  return b;
}

window.agentTabsRender = function (tabs) {
  const box = document.getElementById('mentionMenu');
  box.innerHTML = '';
  box.dataset.mode = 'mention';
  box.appendChild(mentionButton(box, 'Semua tab (@all)', ' @all '));
  (tabs || []).forEach(function (t) {
    const b = mentionButton(box, t.index + '. ' + t.title, ' @tab ' + t.index + ' ');
    b.title = t.url;
    box.appendChild(b);
  });
  box.hidden = false;
};

document.getElementById('mention').onclick = () => send({ op: 'agentTabs' });
