// Draws the module tree from assets/nav.js into the sidebar.
// Pages work without this file: the sidebar already holds a static module list.
// Text is only ever set with textContent and hrefs only with setAttribute after an
// allowlist test; nothing here builds markup from strings.
(function () {
  "use strict";
  var nav = window.TELOSDOC_NAV;
  var host = document.getElementById("sidebar-tree");
  if (!host || !nav || nav.schema !== 1 || !Array.isArray(nav.modules)) return;
  var root = host.getAttribute("data-root") || "";
  var current = host.getAttribute("data-current") || "";
  var SAFE = /^[A-Za-z0-9_.~\/-]+\.html$/;

  function label(text, href, tag) {
    var node = document.createElement(href && SAFE.test(href) ? "a" : tag || "span");
    node.textContent = text;
    if (node.localName === "a") {
      node.setAttribute("href", root + href);
      if (href === current) node.setAttribute("aria-current", "page");
    }
    return node;
  }

  function entry(name) {
    return { name: name, href: null, kids: new Map(), declarations: [] };
  }

  var top = entry("");
  var rootModule = null;
  nav.modules.forEach(function (module) {
    if (module.path.length === 0) {
      rootModule = entry("<root>");
      rootModule.href = module.href;
      rootModule.declarations = module.declarations;
      return;
    }
    var node = top;
    module.path.forEach(function (part) {
      if (!node.kids.has(part)) node.kids.set(part, entry(part));
      node = node.kids.get(part);
    });
    node.href = module.href;
    node.declarations = module.declarations;
  });

  // Returns the list item for `node` and whether the current page is inside it.
  function build(node) {
    var item = document.createElement("li");
    var holds = node.href === current;
    var list = document.createElement("ul");
    node.kids.forEach(function (kid) {
      var child = build(kid);
      holds = holds || child.holds;
      list.appendChild(child.item);
    });
    node.declarations.forEach(function (declaration) {
      var row = document.createElement("li");
      row.appendChild(label(declaration.path.join("."), declaration.href));
      holds = holds || declaration.href === current;
      list.appendChild(row);
    });
    if (!list.firstChild) {
      item.appendChild(label(node.name, node.href));
      return { item: item, holds: holds };
    }
    var details = document.createElement("details");
    var summary = document.createElement("summary");
    summary.appendChild(label(node.name, node.href));
    details.appendChild(summary);
    details.appendChild(list);
    if (holds) details.setAttribute("open", "");
    item.appendChild(details);
    return { item: item, holds: holds };
  }

  var tree = document.createElement("ul");
  tree.className = "tree";
  if (rootModule) tree.appendChild(build(rootModule).item);
  top.kids.forEach(function (kid) {
    tree.appendChild(build(kid).item);
  });
  var title = document.createElement("p");
  title.className = "sidebar-title";
  title.textContent = "Modules";
  host.replaceChildren(title, tree);
})();

// Below the two-column breakpoint the sidebar starts collapsed behind its "Modules" summary.
// Without this script (or above the breakpoint, where the summary is hidden) it stays open.
(function () {
  "use strict";
  var details = document.querySelector(".sidebar-details");
  if (details && window.matchMedia && window.matchMedia("(max-width: 50rem)").matches) {
    details.removeAttribute("open");
  }
})();
