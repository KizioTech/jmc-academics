/* JMC Academics — small progressive enhancements.
   Everything here is optional: reading, links, callouts, printing, and
   keyboard-scrolling long equations work without JavaScript. This file adds
   the print button, opens the table of contents on wide screens, expands
   solutions while printing, and runs search. */

(function () {
  "use strict";

  var TYPE_LABELS = {
    notes: "Notes",
    worked_examples: "Worked examples",
    reference: "Reference",
    tutorial: "Tutorial"
  };

  function setupPrint() {
    var buttons = document.querySelectorAll("[data-print]");
    for (var i = 0; i < buttons.length; i++) {
      buttons[i].hidden = false;
      buttons[i].addEventListener("click", function () {
        window.print();
      });
    }

    var opened = [];
    window.addEventListener("beforeprint", function () {
      opened = [];
      var details = document.querySelectorAll("details");
      for (var j = 0; j < details.length; j++) {
        if (!details[j].open) {
          details[j].open = true;
          opened.push(details[j]);
        }
      }
    });
    window.addEventListener("afterprint", function () {
      for (var j = 0; j < opened.length; j++) {
        opened[j].open = false;
      }
      opened = [];
    });
  }

  function setupToc() {
    if (!window.matchMedia) {
      return;
    }
    var desktop = window.matchMedia("(min-width: 1000px)");
    function sync() {
      var items = document.querySelectorAll("details.toc-details, details.book-toc-details");
      for (var i = 0; i < items.length; i++) {
        var item = items[i];
        if (desktop.matches) {
          if (!item.open) {
            item.open = true;
            item.dataset.autoOpened = "1";
          }
        } else if (item.dataset.autoOpened === "1") {
          item.open = false;
          delete item.dataset.autoOpened;
        }
      }
    }
    sync();
    if (desktop.addEventListener) {
      desktop.addEventListener("change", sync);
    } else if (desktop.addListener) {
      desktop.addListener(sync);
    }
  }

  function words(value) {
    var text = String(value == null ? "" : value).toLowerCase();
    var matches = text.match(/[\p{L}\p{N}]+/gu);
    return matches || [];
  }

  function scoreEntry(entry, tokens) {
    var fields = [
      { words: words(entry.title), weight: 100, whole: 25 },
      { words: words((entry.tags || []).join(" ")), weight: 60, whole: 10 },
      { words: words((entry.headings || []).join(" ")), weight: 40, whole: 10 },
      { words: words(entry.description), weight: 20, whole: 5 }
    ];
    var score = 0;
    for (var t = 0; t < tokens.length; t++) {
      var token = tokens[t];
      var best = 0;
      for (var f = 0; f < fields.length; f++) {
        var list = fields[f].words;
        for (var w = 0; w < list.length; w++) {
          if (list[w] === token) {
            best = Math.max(best, fields[f].weight + fields[f].whole);
          } else if (list[w].indexOf(token) === 0) {
            best = Math.max(best, fields[f].weight);
          }
        }
      }
      if (best === 0) {
        return 0;
      }
      score += best;
    }
    return score;
  }

  function titleCase(slug) {
    return String(slug || "")
      .split("-")
      .filter(Boolean)
      .map(function (part) {
        return part.charAt(0).toUpperCase() + part.slice(1);
      })
      .join(" ");
  }

  function setupSearch() {
    var resultsEl = document.getElementById("search-results");
    if (!resultsEl) {
      return;
    }
    var statusEl = document.getElementById("search-status");
    var input = document.getElementById("search-input");
    var params = new URLSearchParams(window.location.search);
    var query = (params.get("q") || "").trim();
    if (input && query) {
      input.value = query;
    }
    if (!query) {
      return;
    }

    statusEl.textContent = "Searching…";
    fetch("/search-index.json")
      .then(function (response) {
        if (!response.ok) {
          throw new Error("HTTP " + response.status);
        }
        return response.json();
      })
      .then(function (data) {
        var tokens = words(query);
        var entries = (data && data.entries) || [];
        if (!tokens.length) {
          statusEl.textContent = "Type a word or phrase to search.";
          return;
        }
        var matches = [];
        for (var i = 0; i < entries.length; i++) {
          var score = scoreEntry(entries[i], tokens);
          if (score > 0) {
            matches.push({ entry: entries[i], score: score });
          }
        }
        matches.sort(function (a, b) {
          if (b.score !== a.score) {
            return b.score - a.score;
          }
          var byTitle = String(a.entry.title).localeCompare(String(b.entry.title));
          if (byTitle !== 0) {
            return byTitle;
          }
          return a.entry.id < b.entry.id ? -1 : a.entry.id > b.entry.id ? 1 : 0;
        });
        renderResults(matches.map(function (m) { return m.entry; }), query);
      })
      .catch(function () {
        resultsEl.textContent = "";
        statusEl.textContent = "";
        statusEl.appendChild(document.createTextNode("Search could not be loaded. Browse the "));
        var link = document.createElement("a");
        link.href = "/library/";
        link.textContent = "Library";
        statusEl.appendChild(link);
        statusEl.appendChild(document.createTextNode(" instead."));
      });
  }

  function renderResults(entries, query) {
    var resultsEl = document.getElementById("search-results");
    var statusEl = document.getElementById("search-status");
    resultsEl.textContent = "";
    statusEl.textContent = "";
    if (!entries.length) {
      statusEl.appendChild(document.createTextNode("No results for '" + query + "'. Try fewer words, or browse the "));
      var libLink = document.createElement("a");
      libLink.href = "/library/";
      libLink.textContent = "Library";
      statusEl.appendChild(libLink);
      statusEl.appendChild(document.createTextNode("."));
      return;
    }
    statusEl.textContent = entries.length === 1
      ? "1 result for '" + query + "'."
      : entries.length + " results for '" + query + "'.";
    for (var i = 0; i < entries.length; i++) {
      var entry = entries[i];
      var li = document.createElement("li");
      var link = document.createElement("a");
      link.href = entry.url;
      link.textContent = entry.title;
      li.appendChild(link);
      var badge = document.createElement("span");
      badge.className = "type-badge";
      badge.textContent = TYPE_LABELS[entry.type] || entry.type;
      li.appendChild(badge);
      var meta = document.createElement("p");
      meta.className = "result-meta";
      meta.textContent = titleCase(entry.subject) + " · " + titleCase(entry.topic);
      li.appendChild(meta);
      var desc = document.createElement("p");
      desc.className = "result-desc";
      desc.textContent = entry.description;
      li.appendChild(desc);
      resultsEl.appendChild(li);
    }
  }

  function init() {
    setupPrint();
    setupToc();
    setupSearch();
  }

  if (document.readyState === "loading") {
    document.addEventListener("DOMContentLoaded", init);
  } else {
    init();
  }
})();
