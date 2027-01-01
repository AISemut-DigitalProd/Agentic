function runOne(a) {
  try {
    var pageResult = runPage(a);
    if (pageResult !== undefined) return pageResult;
    var inputResult = runInput(a);
    if (inputResult !== undefined) return inputResult;
    var parityResult = runParity(a);
    if (parityResult !== undefined) return parityResult;
    return runElement(a);
  } catch (e) { return 'error: ' + e.message; }
}

if (root.action === 'batch' && Array.isArray(root.steps)) return runBatch(root);
return runOne(root);
