const MENTION_ITEM_STYLE = 'display:block;width:100%;text-align:left;padding:6px 10px;background:none;border:0;color:var(--fg);font:inherit;cursor:pointer';

function mentionButton(box, label, insertText) {
  const b = document.createElement('button');
  b.textContent = label;
  b.style.cssText = MENTION_ITEM_STYLE;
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
  box.appendChild(mentionButton(box, 'All tabs (@all)', ' @all '));
  (tabs || []).forEach(function (t) {
    const b = mentionButton(box, t.index + '. ' + t.title, ' @tab ' + t.index + ' ');
    b.title = t.url;
    box.appendChild(b);
  });
  box.hidden = false;
};

document.getElementById('mention').onclick = () => send({ op: 'agentTabs' });
