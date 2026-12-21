const DRAG_THRESHOLD_PX = 4;
const CLICK_EXPRESSION = 'wink';
const DRAGGING_CLASS = 'dragging';

let dragStart = null;
let dragPending = null;
let dragFrame = 0;
let dragMoved = false;

const flushDrag = () => {
  dragFrame = 0;
  if (!dragPending) return;
  const { dx, dy } = dragPending;
  dragPending = null;
  petInvoke('drag_move', { dx, dy });
};

const beginDrag = () => {
  dragMoved = true;
  petUi.dragging = true;
  petWrapEl.classList.add(DRAGGING_CLASS);
  MochiAnimator.refreshPlayback();
  petInvoke('drag_begin');
};

const finishDrag = () => {
  if (!dragStart) return;
  const wasMoved = dragMoved;
  dragStart = null;
  dragMoved = false;
  dragPending = null;
  if (!wasMoved) return;
  petUi.dragging = false;
  petWrapEl.classList.remove(DRAGGING_CLASS);
  MochiAnimator.refreshPlayback();
  petInvoke('drag_end');
};

const onPointerDown = event => {
  if (event.button !== 0) return;
  petWrapEl.setPointerCapture(event.pointerId);
  dragStart = { x: event.screenX, y: event.screenY };
  dragMoved = false;
};

const onPointerMove = event => {
  if (!dragStart) return;
  const dx = event.screenX - dragStart.x;
  const dy = event.screenY - dragStart.y;
  if (!dragMoved && Math.hypot(dx, dy) < DRAG_THRESHOLD_PX) return;
  if (!dragMoved) beginDrag();
  dragPending = { dx, dy };
  if (!dragFrame) dragFrame = requestAnimationFrame(flushDrag);
};

const onPointerUp = () => {
  if (!dragStart) return;
  if (!dragMoved) {
    dragStart = null;
    setPanel(!petUi.panelOpen);
    MochiAnimator.playOnce(CLICK_EXPRESSION);
    return;
  }
  finishDrag();
};

petWrapEl.addEventListener('pointerdown', onPointerDown);
petWrapEl.addEventListener('pointermove', onPointerMove);
petWrapEl.addEventListener('pointerup', onPointerUp);
petWrapEl.addEventListener('pointercancel', finishDrag);
petWrapEl.addEventListener('lostpointercapture', finishDrag);
window.addEventListener('blur', finishDrag);
petWrapEl.addEventListener('keydown', event => {
  if (event.key !== 'Enter' && event.key !== ' ') return;
  event.preventDefault();
  setPanel(!petUi.panelOpen);
});
