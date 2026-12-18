(function () {
  try {
    if (window.__agenticDiag) return;
    var LIMIT = 200;
    var TEXT_LIMIT = 900;
    var FAILED_STATUS = 400;
    var d = { console: [], errors: [], network: [], started: Date.now() };
    function push(list, value) {
      list.push(value);
      if (list.length > LIMIT) list.shift();
    }
    function stringify(value) {
      try {
        return typeof value === "string" ? value : JSON.stringify(value);
      } catch (_) {
        return String(value);
      }
    }
    ["error", "warn"].forEach(function (level) {
      try {
        var original = console[level];
        console[level] = function () {
          try {
            var text = Array.prototype.slice.call(arguments).map(stringify).join(" ");
            push(d.console, { level: level, text: text.slice(0, TEXT_LIMIT), at: Date.now() });
          } catch (_) {}
          return original.apply(console, arguments);
        };
      } catch (_) {}
    });
    window.addEventListener("error", function (e) {
      try {
        var t = e.target;
        if (t && t !== window && (t.tagName === "SCRIPT" || t.tagName === "LINK" || t.tagName === "IMG")) {
          push(d.network, { type: "resource", url: String(t.src || t.href || ""), at: Date.now() });
        } else {
          push(d.errors, { msg: String(e.message || "error"), line: e.lineno || 0, at: Date.now() });
        }
      } catch (_) {}
    }, true);
    window.addEventListener("unhandledrejection", function (e) {
      try {
        var reason = (e.reason && e.reason.message) || e.reason;
        push(d.errors, { msg: "Unhandled rejection: " + String(reason), at: Date.now() });
      } catch (_) {}
    });
    var originalFetch = window.fetch;
    if (originalFetch) {
      window.fetch = function () {
        var url = "";
        try {
          url = String((arguments[0] && arguments[0].url) || arguments[0]);
        } catch (_) {}
        return originalFetch.apply(this, arguments).then(function (r) {
          if (r && r.status >= FAILED_STATUS) push(d.network, { type: "fetch", url: url, status: r.status, at: Date.now() });
          return r;
        }).catch(function (err) {
          push(d.network, { type: "fetch", url: url, error: String(err), at: Date.now() });
          throw err;
        });
      };
    }
    if (window.XMLHttpRequest) {
      var send = XMLHttpRequest.prototype.send;
      var open = XMLHttpRequest.prototype.open;
      XMLHttpRequest.prototype.open = function (method, url) {
        try {
          this.__agenticUrl = String(url);
        } catch (_) {}
        return open.apply(this, arguments);
      };
      XMLHttpRequest.prototype.send = function () {
        var xhr = this;
        xhr.addEventListener("loadend", function () {
          try {
            if (xhr.status >= FAILED_STATUS) push(d.network, { type: "xhr", url: xhr.__agenticUrl || "", status: xhr.status, at: Date.now() });
          } catch (_) {}
        });
        return send.apply(this, arguments);
      };
    }
    window.__agenticDiag = d;
  } catch (_) {}
})();
