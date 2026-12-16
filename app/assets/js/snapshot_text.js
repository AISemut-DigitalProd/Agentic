(function(){
  var t = document.body ? document.body.innerText : '';
  return JSON.stringify({
    url: location.href,
    title: document.title,
    text: t.replace(/\s+/g,' ').slice(0, __SNAPSHOT_TEXT_CHARS__)
  });
})()
