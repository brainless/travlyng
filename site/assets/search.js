// Client-side search over search-index.json. No dependencies, no external requests.
(function () {
  var script = document.currentScript;
  var root = script.getAttribute("data-root") || "../";
  var input = document.getElementById("q");
  var list = document.getElementById("results");
  var status = document.getElementById("search-status");
  var form = document.getElementById("search-form");
  var labels = { place: "Place", sight: "Sight", route: "Route", constraint: "Limit" };
  var index = null;

  function words(q) {
    return q.toLowerCase().split(/\s+/).filter(Boolean);
  }

  function wordStarts(text, w) {
    return text.split(/[^a-z0-9]+/).some(function (t) { return t.indexOf(w) === 0; });
  }

  // Every query word must match: by word prefix or substring of name, tags or text.
  function score(item, ws) {
    var name = item.name.toLowerCase();
    var tags = (item.tags || []).join(" ").toLowerCase();
    var total = 0;
    for (var i = 0; i < ws.length; i++) {
      var w = ws[i], s = 0;
      if (name.indexOf(w) === 0) s = 100;
      else if (wordStarts(name, w)) s = 80;
      else if (name.indexOf(w) >= 0) s = 60;
      else if (wordStarts(tags, w)) s = 40;
      else if (tags.indexOf(w) >= 0) s = 30;
      else if (wordStarts(item.text, w)) s = 20;
      else if (item.text.indexOf(w) >= 0) s = 10;
      if (s === 0) return 0;
      total += s;
    }
    return total;
  }

  function render(q) {
    list.textContent = "";
    var ws = words(q);
    if (!ws.length) { status.textContent = ""; return; }
    var hits = index
      .map(function (it) { return { it: it, s: score(it, ws) }; })
      .filter(function (h) { return h.s > 0; })
      .sort(function (a, b) { return b.s - a.s || a.it.name.localeCompare(b.it.name); });
    if (!hits.length) {
      status.textContent = "No results for \u201c" + q + "\u201d. Try a place name or a tag such as tea or permit.";
      return;
    }
    status.textContent = hits.length + (hits.length === 1 ? " result" : " results");
    hits.forEach(function (h) {
      var li = document.createElement("li");
      var a = document.createElement("a");
      a.href = root + h.it.url;
      a.textContent = h.it.name;
      var kind = document.createElement("span");
      kind.className = "badge kind";
      kind.textContent = labels[h.it.type] || h.it.type;
      li.appendChild(a);
      li.appendChild(document.createTextNode(" "));
      li.appendChild(kind);
      if (h.it.tags && h.it.tags.length) {
        var t = document.createElement("div");
        t.className = "meta";
        t.textContent = h.it.tags.join(", ");
        li.appendChild(t);
      }
      list.appendChild(li);
    });
  }

  function run() {
    var q = input.value.trim();
    if (window.history && history.replaceState) {
      var url = location.pathname + (q ? "?q=" + encodeURIComponent(q) : "");
      history.replaceState(null, "", url);
    }
    if (index) render(q);
  }

  form.addEventListener("submit", function (e) { e.preventDefault(); run(); });
  input.addEventListener("input", run);

  var initial = new URLSearchParams(location.search).get("q") || "";
  input.value = initial;

  status.textContent = "Loading…";
  fetch(root + "search-index.json")
    .then(function (r) { if (!r.ok) throw new Error(r.status); return r.json(); })
    .then(function (data) { index = data; status.textContent = ""; render(input.value.trim()); })
    .catch(function () {
      status.textContent = "Search needs the site to be served over http (see run-site.sh).";
    });
})();
