var BATCH_MIN_DELAY_MS = 80;
var BATCH_MAX_DELAY_MS = 3000;
var BATCH_DEFAULT_DELAY_MS = 350;
var BATCH_MAX_STEPS = 10;
var BATCH_JS_ACTIONS = {click:1,dblclick:1,click_xy:1,hover:1,drag:1,type:1,scroll:1,press:1,shortcut:1,select:1,check:1,eval_js:1};

function runBatch(root) {
  var delay = Math.max(BATCH_MIN_DELAY_MS, Math.min(BATCH_MAX_DELAY_MS, Number(root.delay_ms) || BATCH_DEFAULT_DELAY_MS));
  var steps = root.steps.slice(0, BATCH_MAX_STEPS);
  return new Promise(function(resolve) {
    var results = [], idx = 0;
    function after() {
      if (idx < steps.length) setTimeout(next, delay); else resolve(results.join(' | '));
    }
    function next() {
      if (idx >= steps.length) { resolve(results.join(' | ')); return; }
      var step = steps[idx++];
      if (!BATCH_JS_ACTIONS[step.action]) {
        results.push(idx + ':skipped ' + step.action + ' (run separately, not inside batch)');
        after();
        return;
      }
      Promise.resolve(runOne(step)).then(function(res) {
        results.push(idx + ':' + res);
        after();
      });
    }
    next();
  });
}
