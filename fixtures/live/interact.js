const byId = (id) => document.getElementById(id);

const report = (id, text) => {
  byId(id).textContent = text;
};

byId('greet').addEventListener('click', () => report('greetResult', 'Hello clicked'));

byId('search').addEventListener('input', (event) => {
  report('searchResult', `Searching: ${event.target.value}`);
});

byId('menu').addEventListener('mouseenter', () => report('hoverResult', 'Menu hovered'));

byId('card').addEventListener('dragstart', (event) => {
  event.dataTransfer.setData('text/plain', 'card');
});

byId('dropZone').addEventListener('dragover', (event) => event.preventDefault());

byId('dropZone').addEventListener('drop', (event) => {
  event.preventDefault();
  report('dropResult', 'Card dropped');
});

const reportControls = () => {
  const size = byId('size').value || 'none';
  const agreed = byId('agree').checked ? 'agreed' : 'not agreed';
  report('controlResult', `Size ${size}, ${agreed}`);
};

byId('size').addEventListener('change', reportControls);
byId('agree').addEventListener('change', reportControls);

byId('command').addEventListener('keydown', (event) => {
  if (event.key === 'Enter') report('keyResult', `Submitted ${event.target.value}`);
  if (event.key === 'Escape') report('keyResult', 'Escape pressed');
});
