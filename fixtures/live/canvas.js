const TARGET = { x: 340, y: 150, radius: 36, label: 'GO' };
const board = document.getElementById('board');
const context = board.getContext('2d');

const drawBoard = () => {
  context.fillStyle = '#e8e8e0';
  context.fillRect(0, 0, board.width, board.height);
  context.fillStyle = '#1d1d1b';
  context.font = '20px sans-serif';
  context.fillText('Click the red GO circle', 20, 40);
  context.fillStyle = '#c0392b';
  context.beginPath();
  context.arc(TARGET.x, TARGET.y, TARGET.radius, 0, Math.PI * 2);
  context.fill();
  context.fillStyle = '#ffffff';
  context.fillText(TARGET.label, TARGET.x - 14, TARGET.y + 7);
};

board.addEventListener('click', (event) => {
  const bounds = board.getBoundingClientRect();
  const distance = Math.hypot(event.clientX - bounds.left - TARGET.x, event.clientY - bounds.top - TARGET.y);
  const hit = distance <= TARGET.radius;
  document.getElementById('hit').textContent = hit ? 'Target GO clicked' : 'Missed the target';
});

drawBoard();
