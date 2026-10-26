// Search box over assets/search-index.js (window.TELOSDOC_INDEX), built entirely by script:
// with scripting disabled the page simply has no search. Text is only ever set with
// textContent and hrefs only after an allowlist test; nothing here builds markup from strings.
(function () {
  "use strict";
  var index = window.TELOSDOC_INDEX;
  var side = document.getElementById("sidebar-tree");
  var header = document.querySelector(".site-header");
  if (!header || !side || !index || index.schema !== 1 || !Array.isArray(index.entries)) return;
  var root = side.getAttribute("data-root") || "";
  var SAFE = /^[A-Za-z0-9_.~\/-]+\.html$/;
  var LIMIT = 20;

  // Lower is better: exact 0, prefix 1, word prefix 2, substring 3; -1 when no match.
  function tier(text, query) {
    var at = text.indexOf(query);
    if (at < 0) return -1;
    if (text.length === query.length) return 0;
    if (at === 0) return 1;
    return /[^a-z0-9]/.test(text.charAt(at - 1)) ? 2 : 3;
  }

  function score(entry, query) {
    var title = tier(entry.title.toLowerCase(), query);
    if (title >= 0) return title;
    var summary = tier(entry.summary.toLowerCase(), query);
    return summary >= 0 ? 4 + summary : -1;
  }

  // Index order is canonical, so a stable sort keeps ties ordered by path.
  function search(query) {
    var found = [];
    for (var i = 0; i < index.entries.length; i++) {
      var s = score(index.entries[i], query);
      if (s >= 0) found.push({ s: s, i: i });
    }
    found.sort(function (a, b) {
      return a.s - b.s || a.i - b.i;
    });
    return found.slice(0, LIMIT).map(function (hit) {
      return index.entries[hit.i];
    });
  }

  var form = document.createElement("div");
  form.className = "search";
  form.setAttribute("role", "search");
  var input = document.createElement("input");
  input.type = "search";
  input.placeholder = "Search (/)";
  input.setAttribute("aria-label", "Search documentation");
  input.setAttribute("autocomplete", "off");
  input.setAttribute("aria-controls", "search-results");
  var list = document.createElement("ul");
  list.id = "search-results";
  list.className = "search-results";
  list.hidden = true;
  form.appendChild(input);
  form.appendChild(list);
  header.appendChild(form);

  var links = [];
  var active = -1;

  function mark(next) {
    if (links.length === 0) return;
    if (active >= 0) links[active].removeAttribute("aria-current");
    active = (next + links.length) % links.length;
    links[active].setAttribute("aria-current", "true");
    links[active].scrollIntoView({ block: "nearest" });
  }

  function close() {
    list.hidden = true;
    links = [];
    active = -1;
    list.replaceChildren();
  }

  function render() {
    var query = input.value.trim().toLowerCase();
    close();
    if (!query) return;
    search(query).forEach(function (entry) {
      if (!SAFE.test(entry.path)) return;
      var item = document.createElement("li");
      var link = document.createElement("a");
      link.setAttribute("href", root + entry.path + (entry.anchor ? "#" + encodeURIComponent(entry.anchor) : ""));
      var title = document.createElement("strong");
      title.textContent = entry.title;
      var kind = document.createElement("small");
      kind.textContent = " " + entry.kind;
      var summary = document.createElement("span");
      summary.textContent = entry.summary;
      link.append(title, kind, document.createElement("br"), summary);
      item.appendChild(link);
      list.appendChild(item);
      links.push(link);
    });
    if (links.length === 0) {
      var none = document.createElement("li");
      none.textContent = "No results";
      list.appendChild(none);
    }
    list.hidden = false;
    mark(links.length ? 0 : -1);
  }

  input.addEventListener("input", render);
  input.addEventListener("keydown", function (event) {
    if (event.key === "ArrowDown") mark(active + 1);
    else if (event.key === "ArrowUp") mark(active - 1);
    else if (event.key === "Enter" && active >= 0) links[active].click();
    else if (event.key === "Escape") {
      input.value = "";
      close();
      input.blur();
    } else return;
    event.preventDefault();
  });
  document.addEventListener("keydown", function (event) {
    var target = event.target;
    var typing = target && (target.localName === "input" || target.localName === "textarea" || target.isContentEditable);
    if (event.key === "/" && !typing && !event.ctrlKey && !event.metaKey && !event.altKey) {
      input.focus();
      event.preventDefault();
    }
  });
  document.addEventListener("click", function (event) {
    if (!form.contains(event.target)) close();
  });
})();
