const IMAGE_OUTPUT_KIND = 'image';
const IMAGE_FILE_URL = /\.(png|jpe?g|webp|gif|svg)(\?|$)/i;
const MINI_IMAGE_CLASS = 'is-img';
const MINI_PREVIEW_HINT = 'Klik untuk membuka tampilan penuh di panel samping';

function isImageOutput(info) {
  return info.kind === IMAGE_OUTPUT_KIND || IMAGE_FILE_URL.test(info.freshUrl);
}

function assignSource(element, url) {
  if (element.dataset.url === url) return;
  element.dataset.url = url;
  element.src = url;
}

function buildMiniImage(item, freshUrl, open) {
  const img = document.createElement('img');
  img.className = 'ag-out-img';
  img.loading = 'lazy';
  img.alt = String(item.title || 'Gambar output');
  assignSource(img, freshUrl);
  img.onclick = function (e) { e.stopPropagation(); open(); };
  return img;
}

function buildMiniFrame(item, freshUrl) {
  const iframe = document.createElement('iframe');
  iframe.className = 'ag-out-iframe';
  iframe.loading = 'lazy';
  iframe.setAttribute('sandbox', 'allow-scripts');
  iframe.title = String(item.title || 'Pratinjau');
  assignSource(iframe, freshUrl);
  return iframe;
}

function buildMiniCanvas(item, info, open) {
  return isImageOutput(info) ? buildMiniImage(item, info.freshUrl, open) : buildMiniFrame(item, info.freshUrl);
}

function buildMiniPreview(item, info, open) {
  const wrap = document.createElement('div');
  wrap.className = 'ag-out-mini';
  wrap.classList.toggle(MINI_IMAGE_CLASS, isImageOutput(info));
  wrap.title = MINI_PREVIEW_HINT;
  wrap.appendChild(buildMiniCanvas(item, info, open));
  return wrap;
}

function syncMiniPreview(card, item, info, open) {
  const wrap = card.querySelector('.ag-out-mini');
  if (!wrap) {
    card.insertBefore(buildMiniPreview(item, info, open), card.querySelector('.ag-out-foot'));
    return;
  }
  const wantsImage = isImageOutput(info);
  const canvas = wrap.querySelector(wantsImage ? '.ag-out-img' : '.ag-out-iframe');
  if (canvas) {
    assignSource(canvas, info.freshUrl);
    if (wantsImage) canvas.onclick = function (e) { e.stopPropagation(); open(); };
    return;
  }
  wrap.replaceChildren(buildMiniCanvas(item, info, open));
  wrap.classList.toggle(MINI_IMAGE_CLASS, wantsImage);
}
