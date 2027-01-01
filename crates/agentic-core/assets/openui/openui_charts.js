(function () {
  if (!window.echarts) return;
  var css = getComputedStyle(document.documentElement);
  function token(name) {
    return css.getPropertyValue(name).trim();
  }
  var palette = [token("--acc"), token("--acc2"), token("--ok"), token("--warn"), "#f472b6", "#2dd4bf", token("--bad")];
  var reduceMotion = window.matchMedia && window.matchMedia("(prefers-reduced-motion: reduce)").matches;
  var compact = new Intl.NumberFormat(undefined, { notation: "compact", maximumFractionDigits: 2 });
  var full = new Intl.NumberFormat(undefined, { maximumFractionDigits: 2 });
  function valueText(value, unit) {
    if (value === null || value === undefined || value === "-") return "–";
    var text = typeof value === "number" ? full.format(value) : String(value);
    return unit ? text + " " + unit : text;
  }
  function styleAxis(axis) {
    if (!axis) return;
    axis.axisLine = { lineStyle: { color: token("--bd") } };
    axis.axisLabel = Object.assign({ color: token("--mut") }, axis.axisLabel || {});
    axis.nameTextStyle = Object.assign({ color: token("--mut") }, axis.nameTextStyle || {});
    if (axis.type === "value") {
      axis.axisLabel.formatter = function (value) {
        return Math.abs(value) >= 10000 ? compact.format(value) : full.format(value);
      };
      axis.splitLine = { lineStyle: { color: token("--bd"), type: "dashed" } };
    }
  }
  function areaGradient(color, opacity) {
    return new echarts.graphic.LinearGradient(0, 0, 0, 1, [
      { offset: 0, color: echarts.color.modifyAlpha(color, opacity * 2.4) },
      { offset: 1, color: echarts.color.modifyAlpha(color, 0) }
    ]);
  }
  function decorate(option, unit) {
    option.color = palette;
    option.backgroundColor = "transparent";
    option.textStyle = { color: token("--fg"), fontFamily: "inherit" };
    if (reduceMotion) option.animation = false;
    option.tooltip = Object.assign(option.tooltip || {}, {
      backgroundColor: token("--card"),
      borderColor: token("--bd"),
      textStyle: { color: token("--fg") },
      valueFormatter: function (value) {
        return Array.isArray(value) ? value.map(function (item) { return valueText(item, unit); }).join(" / ") : valueText(value, unit);
      }
    });
    if (option.legend) option.legend.textStyle = { color: token("--mut") };
    styleAxis(option.xAxis);
    styleAxis(option.yAxis);
    (option.series || []).forEach(function (series, index) {
      var color = palette[index % palette.length];
      if (series.areaStyle) series.areaStyle = { color: areaGradient(color, series.areaStyle.opacity || 0.1) };
      if (series.type === "pie") {
        series.itemStyle.borderColor = token("--card");
        series.label.color = token("--mut");
      }
      if (series.label && series.type === "bar") series.label.color = token("--mut");
      if (series.markPoint) series.markPoint.label = { color: "#fff", fontSize: 10, formatter: function (point) { return compact.format(point.value); } };
    });
    return option;
  }
  document.querySelectorAll("[data-oui-echart]").forEach(function (host) {
    var source = host.querySelector('script[type="application/json"]');
    if (!source) return;
    var option;
    try {
      option = JSON.parse(source.textContent);
    } catch (error) {
      return;
    }
    var chart = echarts.init(host, null, { renderer: "svg" });
    chart.setOption(decorate(option, host.getAttribute("data-unit") || ""));
    if (window.ResizeObserver) {
      new ResizeObserver(function () {
        chart.resize();
      }).observe(host);
    }
  });
})();
