var SURFACE_MIN_PX = 40;

function isSurface(el) {
  return !!el && (el.tagName === 'IFRAME' || el.tagName === 'CANVAS');
}

function primarySurface() {
  try {
    var surfaces = document.querySelectorAll('canvas,iframe');
    for (var s = 0; s < surfaces.length; s++) {
      var sr = surfaces[s].getBoundingClientRect();
      if (sr.width >= SURFACE_MIN_PX && sr.height >= SURFACE_MIN_PX && sr.bottom > 0 && sr.top < innerHeight && sr.right > 0 && sr.left < innerWidth) return surfaces[s];
    }
  } catch (_) {}
  return null;
}
