(function () {
  function normalize(cell) {
    return (cell ? cell.textContent : "").trim().replace(/,/g, "");
  }
  function numeric(text) {
    var value = parseFloat(text);
    return isFinite(value) ? value : null;
  }
  document.querySelectorAll("[data-oui-table]").forEach(function (table) {
    var body = table.querySelector("tbody");
    if (!body) return;
    table.querySelectorAll("th[data-col]").forEach(function (th) {
      function sort() {
        var column = Number(th.getAttribute("data-col"));
        var direction = th.getAttribute("data-dir") === "asc" ? -1 : 1;
        table.querySelectorAll("th[data-col]").forEach(function (other) {
          other.removeAttribute("data-dir");
          other.setAttribute("aria-sort", "none");
        });
        th.setAttribute("data-dir", direction === 1 ? "asc" : "desc");
        th.setAttribute("aria-sort", direction === 1 ? "ascending" : "descending");
        Array.prototype.slice
          .call(body.querySelectorAll("tr"))
          .sort(function (a, b) {
            var left = normalize(a.children[column]);
            var right = normalize(b.children[column]);
            var leftNumber = numeric(left);
            var rightNumber = numeric(right);
            if (leftNumber !== null && rightNumber !== null) {
              return (leftNumber - rightNumber) * direction;
            }
            return left.localeCompare(right) * direction;
          })
          .forEach(function (row) {
            body.appendChild(row);
          });
      }
      th.addEventListener("click", sort);
      th.addEventListener("keydown", function (event) {
        if (event.key === "Enter" || event.key === " ") {
          event.preventDefault();
          sort();
        }
      });
    });
  });
  document.querySelectorAll("[data-oui-search]").forEach(function (input) {
    var table = document.getElementById(input.getAttribute("data-oui-search"));
    if (!table) return;
    input.addEventListener("input", function () {
      var query = input.value.toLowerCase();
      table.querySelectorAll("tbody tr").forEach(function (row) {
        row.hidden = query.length > 0 && row.textContent.toLowerCase().indexOf(query) < 0;
      });
    });
  });
  document.querySelectorAll("[data-oui-tabs]").forEach(function (widget) {
    var buttons = widget.querySelectorAll("[data-oui-tab]");
    buttons.forEach(function (button) {
      button.addEventListener("click", function () {
        var id = button.getAttribute("data-oui-tab");
        buttons.forEach(function (other) {
          var active = other === button;
          other.classList.toggle("on", active);
          other.setAttribute("aria-selected", active ? "true" : "false");
        });
        widget.querySelectorAll("[data-oui-panel]").forEach(function (panel) {
          panel.hidden = panel.getAttribute("data-oui-panel") !== id;
        });
      });
    });
  });
})();
