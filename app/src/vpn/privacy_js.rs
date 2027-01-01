pub const PRIVACY_SHIELD_JS: &str = r#"(function(){
if(window.__mochiShieldApplied)return;
window.__mochiShieldApplied=true;
try{
  Object.defineProperty(navigator,'globalPrivacyControl',{value:true,configurable:true});
}catch(_){}
var BLOCK_HOSTS=['doubleclick.net','googlesyndication.com','googleadservices.com','google-analytics.com','googletagmanager.com','adservice.google.com','facebook.net/en_US/fbevents','connect.facebook.net','ads.twitter.com','analytics.tiktok.com','taboola.com','outbrain.com','criteo.com','scorecardresearch.com','hotjar.com'];
var origFetch=window.fetch;
if(typeof origFetch==='function'){
  window.fetch=function(input,init){
    try{
      var url=typeof input==='string'?input:(input&&input.url?input.url:'');
      for(var i=0;i<BLOCK_HOSTS.length;i++){
        if(url.indexOf(BLOCK_HOSTS[i])!==-1)return Promise.resolve(new Response('',{status:204}));
      }
    }catch(_){}
    return origFetch.apply(this,arguments);
  };
}
function rejectCookies(){
  var sels=['#onetrust-reject-all-handler','button[id*="reject" i]','button[class*="reject" i]','button[data-testid*="reject" i]','.CybotCookiebotDialogBodyButton[id*="Decline"]','button[aria-label*="Reject all" i]'];
  for(var i=0;i<sels.length;i++){
    var btn=document.querySelector(sels[i]);
    if(btn&&btn.offsetParent!==null){try{btn.click();}catch(_){}return;}
  }
}
if(document.readyState==='loading')document.addEventListener('DOMContentLoaded',rejectCookies,{once:true});
else setTimeout(rejectCookies,350);
})();"#;
