const LIVE_SEGMENT_CLASS = 'live-seg';

let runTokens = emptyTokenTotals();

function liveStripElement() {
  return document.getElementById('liveStrip');
}

function renderLiveCounts() {
  const counts = document.getElementById('liveCounts');
  if (!counts) return;
  counts.textContent = 'Masuk ' + formatTokenCount(runTokens.input) + ' · Cache ' +
    formatTokenCount(runTokens.cache) + ' · Keluar ' + formatTokenCount(runTokens.output);
}

function liveSegments() {
  return document.getElementById('liveSegments');
}

function clearLiveSegments() {
  const segments = liveSegments();
  if (segments) segments.innerHTML = '';
}

function addLiveSegment() {
  const segments = liveSegments();
  if (!segments) return;
  segments.querySelectorAll('.' + LIVE_SEGMENT_CLASS + '.active').forEach(seg => seg.classList.remove('active'));
  const segment = document.createElement('span');
  segment.className = LIVE_SEGMENT_CLASS + ' active';
  segments.appendChild(segment);
}

function showLiveStrip() {
  const strip = liveStripElement();
  if (strip) strip.hidden = false;
}

function hideLiveStrip() {
  const strip = liveStripElement();
  if (strip) strip.hidden = true;
}

function startLiveStrip() {
  runTokens = emptyTokenTotals();
  clearLiveSegments();
  renderLiveCounts();
  showLiveStrip();
}

function noteLiveUsage(sample) {
  addTokenTotals(runTokens, sample);
  renderLiveCounts();
}

renderLiveCounts();
