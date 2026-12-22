var AGENTIC_FP_TEXT = 120;
var AGENTIC_FP_SEPARATOR = '|';

function agenticContext() {
  agenticClearRefs(document);
  var nodes = agenticCollect(AGENTIC_SELECTOR, AGENTIC_MAX_CANDIDATES, AGENTIC_MAX_SHADOW_DEPTH);
  var out = agenticElements(nodes, AGENTIC_MAX_ELEMENTS);
  var active = agenticActive();
  var rawText = agenticPageText();
  var fp = [location.href, rawText.length, out.length, active ? active.tag : '', rawText.slice(0, AGENTIC_FP_TEXT)]
    .join(AGENTIC_FP_SEPARATOR);
  return JSON.stringify({
    ready: document.readyState,
    url: location.href,
    title: document.title,
    viewport: { w: innerWidth, h: innerHeight },
    active: active,
    canvases: agenticCanvases(AGENTIC_MAX_CANVASES),
    fp: fp,
    text: rawText.slice(0, AGENTIC_TEXT_LIMIT),
    elements: out,
    webmcp: agenticSiteTools(),
    snapshot: agenticNextSnapshot(),
    marks: agenticMarks(out),
    dialog: agenticDialogTitle(),
    scroll: { y: Math.round(scrollY), height: Math.round(document.body ? document.body.scrollHeight : 0) }
  });
}
