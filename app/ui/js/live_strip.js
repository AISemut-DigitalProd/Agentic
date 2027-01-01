const LIVE_SEGMENT_CLASS = 'live-seg';

let runTokens = emptyTokenTotals();

function liveStripElement() {
  return document.getElementById('liveStrip');
}

function renderLiveCounts() {
  const counts = document.getElementById('liveCounts');
  if (!counts) return;
  const cacheText = typeof formatCacheWithRate === 'function'
    ? formatCacheWithRate(runTokens.cache, runTokens.input)
    : formatTokenCount(runTokens.cache);
  counts.textContent = 'In ' + formatTokenCount(runTokens.input) + ' · Cache ' +
    cacheText + ' · Out ' + formatTokenCount(runTokens.output);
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
  if (strip) {
    strip.hidden = false;
    strip.classList.remove('is-done');
  }
}

function finishLiveStrip() {
  const strip = liveStripElement();
  if (!strip) return;
  if (runTokens.input > 0 || runTokens.output > 0) {
    strip.hidden = false;
    strip.classList.add('is-done');
  } else {
    strip.hidden = true;
    strip.classList.remove('is-done');
  }
}

function hideLiveStrip() {
  const strip = liveStripElement();
  if (strip) {
    strip.hidden = true;
    strip.classList.remove('is-done');
  }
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
