/* Friheim Market UI — shared full-screen Auction House (Allan,
   2026-12-27). Canonical copy: friheim-market-ui/web/. The site
   (friheim-site/src/lib/market-ui/) and the launcher
   (rpatchur/assets/friheim-index.html, between the market-ui
   markers) vendor this file byte-for-byte; change it here first,
   then re-vendor. Plain JavaScript, no build step, no framework.
   The host supplies transport only:

     FriheimMarketUI.mount(el, {
       realmLabel: () => "Midgard Pure",
       load: (tab, params) => Promise<body>,   // API-shaped body
       act: (action, params) => Promise<{message}>,
     })

   tabs: browse | orders | mine | claims | history | categories |
   characters | preview | detail | order_detail
   actions: buy | cancel_listing | cancel_order

   Rules rendered here, enforced by the server/API: prices are
   per unit in ONE currency and never convert; price ranges and
   price sorts only compare inside one currency; website/launcher
   buying is zeny-only with an offline paying character, every
   other unit is paid in game; publishing, buy-order creation,
   selling into an order and collecting claims stay in game.
   Empty search is a normal state: it browses everything. */
(function (global) {
  "use strict";
  var CATEGORIES = [
    ["all", "All Items"], ["weapon", "Weapons"], ["armor", "Armor"],
    ["costume", "Costumes"], ["shadow", "Shadow gear"],
    ["card", "Cards"], ["consumable", "Consumables"],
    ["ammo", "Ammunition"], ["pet", "Pets"], ["etc", "Etc."],
    ["other", "Other"],
  ];
  var SECTIONS = [
    ["browse", "Browse"], ["sell", "Sell / Publish"],
    ["orders", "Buy Orders"], ["mine", "My Listings"],
    ["claims", "Claims"], ["history", "History"],
  ];
  var FAMILIES = ["", "barter", "episode", "episode-coin",
    "episode-token", "valuable", "blessings", "credits", "cosmetics"];
  var SORTS = [
    ["price_asc", "Price: low to high (per currency)"],
    ["price_desc", "Price: high to low (per currency)"],
    ["ending", "Ending soonest"], ["newest", "Newest first"],
    ["amount_desc", "Largest quantity"],
  ];

  function esc(v) {
    return String(v == null ? "" : v).replace(/[&<>"']/g, function (c) {
      return { "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;",
        "'": "&#39;" }[c];
    });
  }
  function fmt(n) { return Number(n || 0).toLocaleString("en-US"); }
  function currencyOf(row) {
    var c = row && row.currency;
    if (c && c.id) return c;
    return { id: "zeny", kind: "zeny", label: "Zeny", itemId: null,
      webBuy: true, inGameOnly: false };
  }
  function unitLabel(c) {
    if (c.id === "zeny") return "zeny";
    if (c.kind === "barter") return "× Item #" + (c.itemId || "?") + " (barter)";
    return c.label || c.id;
  }
  function priceText(price, row) {
    var c = currencyOf(row);
    return c.id === "zeny" ? fmt(price) + "z"
      : fmt(price) + " " + unitLabel(c);
  }
  // Table price cell: amount big, unit + each/total underneath,
  // so long unit labels wrap instead of overlapping the next cell.
  function priceCell(price, row, suffix) {
    var c = currencyOf(row);
    var main = c.id === "zeny" ? fmt(price) + "z" : fmt(price);
    var sub = (c.id === "zeny" ? "" : unitLabel(c) + " · ") + suffix;
    return '<span class="fmui-price fmui-num">' + esc(main) +
      "<small>" + esc(sub) + "</small></span>";
  }
  function webBuy(row) {
    var c = currencyOf(row);
    return c.id === "zeny" && c.webBuy !== false;
  }
  function refineOf(row) {
    if (row.refine != null) return Number(row.refine) || 0;
    return (row.props && Number(row.props.refine)) || 0;
  }
  function itemTitle(row) {
    var r = refineOf(row);
    var name = row.itemName || ("Item #" + row.itemId);
    return (r > 0 ? "+" + r + " " : "") + name;
  }
  function propsText(row) {
    var bits = [];
    var p = row.props || {};
    var cards = p.cards || row.cards || [];
    if (cards.length) bits.push("cards " + cards.map(function (c) {
      return "#" + c; }).join(", "));
    if (p.options && p.options.length) bits.push("options " +
      p.options.map(function (o) { return "#" + o.id + " +" + o.value; })
        .join(", "));
    if (p.grade > 0) bits.push("grade " + p.grade);
    if (p.identified === false) bits.push("unidentified");
    if (p.broken) bits.push("broken");
    if (row.slots > 0) bits.push(row.slots + " slot" + (row.slots > 1 ? "s" : ""));
    if (row.equipLevelMin > 0) bits.push("Lv " + row.equipLevelMin + "+");
    if (row.category && row.category !== "other") bits.push(row.category);
    if (row.segment === "cosmetic") bits.push("Cosmetics");
    return bits.join(" · ");
  }
  function dateText(iso) {
    if (!iso) return "";
    var d = new Date(iso);
    return isNaN(d) ? String(iso).slice(0, 10)
      : d.toLocaleString("en-GB", { day: "2-digit", month: "short",
          hour: "2-digit", minute: "2-digit" });
  }

  function mount(el, host) {
    var state = {
      tab: "browse", page: 1, pageSize: 25, total: 0, pages: 0,
      q: "", currency: "", category: "all", sort: "price_asc",
      minPrice: "", maxPrice: "", refineMin: "", refineMax: "",
      cards: "any", cardId: "", slotsMin: "", levelMin: "",
      levelMax: "", characters: [], payer: "", claimsTotal: null,
      categoryCounts: {}, currencies: [], selected: null,
      detail: null, confirmKey: null, busy: false, body: null,
      publish: { currency: "zeny", price: "", quantity: "1",
        result: null, error: "" },
    };
    el.classList.add("fmui");
    el.innerHTML =
      '<div class="fmui-head"><h3>Auction House</h3>' +
      '<span class="fmui-realm" data-f="realm"></span>' +
      '<span class="spacer"></span>' +
      '<label class="fmui-payer">Paying character (zeny, must be offline)' +
      '<select data-f="payer" aria-label="Paying character"></select></label>' +
      '<button type="button" data-f="refresh">Refresh</button>' +
      '<button type="button" data-f="full" aria-pressed="false">Full screen</button>' +
      "</div>" +
      '<div class="fmui-body"><aside class="fmui-rail">' +
      '<nav aria-label="Auction House sections"><h4>Market</h4>' +
      '<div class="fmui-nav" data-f="nav"></div></nav>' +
      '<div data-f="cats-wrap"><h4>Categories</h4>' +
      '<div class="fmui-cats" data-f="cats"></div></div>' +
      '<div data-f="filters-wrap"><h4>Filters</h4>' +
      '<div class="fmui-filters">' +
      '<label>Price unit<select data-f="currency">' +
      '<option value="">All units</option><option value="zeny">Zeny</option>' +
      '<option value="barter">Barter items</option>' +
      '<option value="episode">Episode coins / tokens</option>' +
      '<option value="episode-coin">Episode coins</option>' +
      '<option value="episode-token">Episode tokens</option>' +
      '<option value="valuable">Valuables</option>' +
      '<option value="blessings">Blessings</option>' +
      '<option value="credits">Credits (earned in game)</option>' +
      '<option value="cosmetics">Cosmetics (separate)</option>' +
      "</select></label>" +
      '<div class="row2"><label>Min price<input data-f="minPrice" ' +
      'type="number" min="0" inputmode="numeric"></label>' +
      '<label>Max price<input data-f="maxPrice" type="number" min="0" ' +
      'inputmode="numeric"></label></div>' +
      '<p class="fmui-hint" data-f="price-hint">A price range needs one ' +
      "exact unit: amounts of different currencies are never compared.</p>" +
      '<div class="row2" data-f="refine-wrap">' +
      '<label>Refine min<input data-f="refineMin" type="number" min="0" max="20"></label>' +
      '<label>Refine max<input data-f="refineMax" type="number" min="0" max="20"></label></div>' +
      '<div data-f="cards-wrap"><label>Cards<select data-f="cards">' +
      '<option value="any">Any cards</option><option value="none">No cards</option>' +
      '<option value="some">Has a card</option></select></label>' +
      '<label>Card item ID<input data-f="cardId" type="number" min="1"></label></div>' +
      '<div class="row2"><label>Slots at least<input data-f="slotsMin" ' +
      'type="number" min="0" max="4"></label>' +
      '<label>Required Lv at most<input data-f="levelMax" type="number" ' +
      'min="0" max="300"></label></div>' +
      '<button type="button" data-f="apply">Apply filters</button>' +
      '<button type="button" data-f="clear">Clear all</button>' +
      "</div></div></aside>" +
      '<section class="fmui-main">' +
      '<form class="fmui-searchbar" data-f="search-form">' +
      '<label class="grow">Search<input data-f="q" type="search" ' +
      'maxlength="64" placeholder="Item ID or seller / buyer name — empty browses everything"></label>' +
      '<label>Sort<select data-f="sort">' +
      SORTS.map(function (s) {
        return '<option value="' + s[0] + '">' + esc(s[1]) + "</option>";
      }).join("") + "</select></label>" +
      '<button type="submit" data-f="search-btn">Search</button></form>' +
      '<div class="fmui-chips" data-f="chips"></div>' +
      '<p class="fmui-msg" data-f="msg" role="status" aria-live="polite"></p>' +
      '<div data-f="content"></div>' +
      '<div data-f="detail"></div>' +
      '<div class="fmui-pager" data-f="pager"></div>' +
      "</section></div>";

    function q(sel) { return el.querySelector('[data-f="' + sel + '"]'); }
    function message(text, isError) {
      var m = q("msg");
      m.textContent = text || "";
      m.className = "fmui-msg" + (text ? (isError ? " err" : " ok") : "");
    }
    function exactCurrency() {
      return FAMILIES.indexOf(state.currency) < 0;
    }
    function syncHead() {
      q("realm").textContent = host.realmLabel ? host.realmLabel() : "";
      var sel = q("payer");
      var keep = state.payer || sel.value;
      sel.innerHTML = state.characters.length
        ? state.characters.map(function (c) {
            var id = c.charId != null ? c.charId : c.id;
            return '<option value="' + esc(id) + '"' +
              (c.online ? " disabled" : "") + ">" + esc(c.name) +
              (c.zeny != null ? " — " + fmt(c.zeny) + "z" : "") +
              (c.online ? " (online)" : "") + "</option>";
          }).join("")
        : '<option value="">No characters on this server yet</option>';
      var usable = state.characters.filter(function (c) { return !c.online; });
      if (keep && usable.some(function (c) {
        return String(c.charId != null ? c.charId : c.id) === String(keep);
      })) sel.value = keep;
      else if (usable.length)
        sel.value = String(usable[0].charId != null ? usable[0].charId
          : usable[0].id);
      state.payer = sel.value;
    }
    function syncRail() {
      q("nav").innerHTML = SECTIONS.map(function (s) {
        var badge = s[0] === "claims" && state.claimsTotal > 0
          ? '<span class="fmui-badge">' + fmt(state.claimsTotal) + "</span>"
          : "";
        return '<button type="button" data-tab="' + s[0] +
          '" aria-pressed="' + (state.tab === s[0]) + '">' +
          esc(s[1]) + badge + "</button>";
      }).join("");
      q("cats").innerHTML = CATEGORIES.map(function (c) {
        var n = state.categoryCounts[c[0]];
        return '<button type="button" data-cat="' + c[0] +
          '" aria-pressed="' + (state.category === c[0]) + '">' +
          esc(c[1]) + (n != null
            ? '<span class="fmui-count">' + fmt(n) + "</span>" : "") +
          "</button>";
      }).join("");
      var market = state.tab === "browse" || state.tab === "orders";
      q("search-form").style.display = market ? "" : "none";
      q("cats-wrap").style.display = market ? "" : "none";
      q("filters-wrap").style.display =
        state.tab === "sell" || state.tab === "claims" ? "none" : "";
      q("refine-wrap").style.display = state.tab === "orders" ? "none" : "";
      q("cards-wrap").style.display = state.tab === "orders" ? "none" : "";
      var exact = exactCurrency();
      q("minPrice").disabled = !exact;
      q("maxPrice").disabled = !exact;
      q("price-hint").textContent = exact
        ? "Price range in " + state.currency + " only."
        : "A price range needs one exact unit: amounts of different " +
          "currencies are never compared.";
    }
    function chips() {
      var list = [];
      function add(key, label) { list.push([key, label]); }
      if (state.q) add("q", "“" + state.q + "”");
      if (state.category !== "all") add("category", state.category);
      if (state.currency) add("currency", state.currency);
      if (state.minPrice !== "") add("minPrice", "≥ " + state.minPrice);
      if (state.maxPrice !== "") add("maxPrice", "≤ " + state.maxPrice);
      if (state.refineMin !== "") add("refineMin", "refine ≥ " + state.refineMin);
      if (state.refineMax !== "") add("refineMax", "refine ≤ " + state.refineMax);
      if (state.cards !== "any") add("cards", "cards: " + state.cards);
      if (state.cardId !== "") add("cardId", "card #" + state.cardId);
      if (state.slotsMin !== "" && Number(state.slotsMin) > 0)
        add("slotsMin", "slots ≥ " + state.slotsMin);
      if (state.levelMax !== "") add("levelMax", "Lv ≤ " + state.levelMax);
      q("chips").innerHTML = list.map(function (c) {
        return '<span class="fmui-chip">' + esc(c[1]) +
          '<button type="button" data-chip="' + c[0] +
          '" aria-label="Remove filter ' + esc(c[1]) + '">×</button></span>';
      }).join("");
    }
    function extendCurrencies(body) {
      if (!body) return;
      var sel = q("currency");
      var seen = {};
      Array.prototype.forEach.call(sel.options, function (o) {
        seen[o.value] = 1;
      });
      function add(id, label) {
        if (!id || seen[id]) return;
        seen[id] = 1;
        var o = document.createElement("option");
        o.value = id; o.textContent = label || id;
        sel.appendChild(o);
      }
      (body.currencies || []).forEach(function (c) {
        if (c && c.id && c.id !== "barter") add(c.id, c.label);
      });
      [].concat(body.items || [], body.listings || [], body.orders || [])
        .forEach(function (r) {
          var c = currencyOf(r);
          if (c.id !== "zeny") add(c.id, unitLabel(c));
        });
      sel.value = state.currency;
    }
    function params() {
      var p = { page: state.page, limit: state.pageSize };
      if (state.q) p.q = state.q;
      if (state.currency) p.currency = state.currency;
      if (state.tab === "browse" || state.tab === "orders") {
        if (state.category !== "all") p.category = state.category;
        p.sort = state.sort;
        if (exactCurrency()) {
          if (state.minPrice !== "") p.minPrice = state.minPrice;
          if (state.maxPrice !== "") p.maxPrice = state.maxPrice;
        }
        if (state.slotsMin !== "" && Number(state.slotsMin) > 0)
          p.slotsMin = state.slotsMin;
        if (state.levelMax !== "") p.levelMax = state.levelMax;
        if (state.tab === "browse") {
          if (state.refineMin !== "") p.refineMin = state.refineMin;
          if (state.refineMax !== "") p.refineMax = state.refineMax;
          if (state.cards !== "any") p.cards = state.cards;
          if (state.cardId !== "") p.cardId = state.cardId;
        }
      }
      return p;
    }
    function rowHtml(row, kind) {
      var who = kind === "order"
        ? (row.mine ? "Your buy order" : "Buyer " + (row.buyerName || ""))
        : (row.mine ? "Your listing" : "Seller " + (row.sellerName || ""));
      var props = propsText(row);
      var total = Number(row.price || 0) * Number(row.amount || 0);
      var selected = state.selected &&
        state.selected.kind === kind &&
        String(state.selected.id) === String(row.id);
      return '<div class="fmui-row' + (selected ? " selected" : "") + '">' +
        '<div class="fmui-item"><span class="fmui-icon" aria-hidden="true">#' +
        esc(row.itemId) + "</span><span><b>" + esc(itemTitle(row)) +
        '</b><div class="fmui-meta">' + esc(who) +
        (row.expiresAt ? " · expires " + esc(dateText(row.expiresAt)) : "") +
        (props ? " · " + esc(props) : "") + "</div></span></div>" +
        '<span class="fmui-num">× ' + fmt(row.amount) + "</span>" +
        priceCell(row.price, row, "each") +
        priceCell(total, row, "total") +
        '<span>' + esc(unitLabel(currencyOf(row))) + "</span>" +
        '<button type="button" data-detail="' + kind + ":" + row.id +
        '">Details</button></div>';
    }
    function tableHead() {
      return '<div class="fmui-thead"><span>Item</span><span>Qty</span>' +
        "<span>Unit price</span><span>Total</span><span>Currency</span>" +
        "<span></span></div>";
    }
    function empty(title, text) {
      return '<div class="fmui-empty"><b>' + esc(title) + "</b>" +
        esc(text) + "</div>";
    }
    function renderBody(body) {
      state.body = body;
      extendCurrencies(body);
      if (body && body.categories) {
        body.categories.forEach(function (c) {
          if (c && c.id && c.count != null)
            state.categoryCounts[c.id] = c.count;
        });
      }
      state.total = Number((body && body.total) || 0);
      state.pages = Number((body && body.pages) || 0);
      var html = "";
      if (body && body.provisioned === false &&
          ["mine", "claims", "history"].indexOf(state.tab) >= 0) {
        html = empty("Not on this server yet",
          "Enter this server in game once, then your listings, claims " +
          "and history appear here.");
      } else if (state.tab === "browse") {
        var items = (body && (body.items || body.listings)) || [];
        html = items.length
          ? '<div class="fmui-table">' + tableHead() +
            items.map(function (r) { return rowHtml(r, "listing"); }).join("") +
            "</div>"
          : empty("No listings match",
              state.q || state.category !== "all" || state.currency
                ? "Try clearing a filter — an empty search browses everything."
                : "Listings appear here as soon as players list items " +
                  "in game (@ah list).");
      } else if (state.tab === "orders") {
        var orders = (body && (body.items || body.orders)) || [];
        html = orders.length
          ? '<div class="fmui-table">' + tableHead() +
            orders.map(function (r) { return rowHtml(r, "order"); }).join("") +
            "</div>"
          : empty("No buy orders match",
              "Create one in game with @ah orders; its price unit is " +
              "escrowed up front.");
      } else if (state.tab === "mine") {
        var mine = [].concat(
          ((body && body.listings) || []).map(function (r) {
            return rowHtml(r, "listing"); }),
          ((body && body.orders) || []).map(function (r) {
            return rowHtml(r, "order"); }));
        html = mine.length
          ? '<div class="fmui-table">' + tableHead() + mine.join("") + "</div>"
          : empty("Nothing listed yet",
              "List items or create buy orders in game with @ah " +
              "(up to 20 each).");
      } else if (state.tab === "claims") {
        var claims = (body && (body.items || body.claims)) || [];
        state.claimsTotal = state.total;
        html = claims.length
          ? '<div class="fmui-table">' + claims.map(function (c) {
              var isItem = c.kind === "item";
              var qty = c.currencyAmount != null && c.currencyAmount > 0
                ? c.currencyAmount : (c.zeny != null ? c.zeny : c.amount);
              return '<div class="fmui-row"><div class="fmui-item">' +
                '<span class="fmui-icon" aria-hidden="true">' +
                (isItem ? "#" + esc(c.itemId) : "◆") + "</span><span><b>" +
                esc(isItem ? itemTitle(c) + " × " + fmt(c.amount)
                  : priceText(qty, c)) + '</b><div class="fmui-meta">' +
                esc(c.note || "") + " · " + esc(dateText(c.createdAt)) +
                (propsText(c) ? " · " + esc(propsText(c)) : "") +
                "</div></span></div><span></span><span></span><span></span>" +
                "<span>Collect in game: <span class=\"fmui-mono\">@ah claims</span></span>" +
                "<span></span></div>";
            }).join("") + "</div>"
          : empty("Nothing to claim",
              "Sale proceeds, expired listings/orders and filled buy " +
              "orders wait here.");
      } else if (state.tab === "history") {
        var hist = (body && (body.items || body.history)) || [];
        html = hist.length
          ? '<div class="fmui-table">' + hist.map(function (h) {
              return '<div class="fmui-row"><div class="fmui-item">' +
                '<span class="fmui-icon" aria-hidden="true">#' +
                esc(h.itemId) + "</span><span><b>" +
                esc((h.kind === "buy" ? "Bought " : "Sold ") +
                  itemTitle(h)) + " × " + fmt(h.amount) +
                '</b><div class="fmui-meta">' +
                esc((h.kind === "buy" ? "from " : "to ") +
                  (h.counterpart || "")) + " · " +
                esc(dateText(h.createdAt)) + "</div></span></div>" +
                '<span class="fmui-num">× ' + fmt(h.amount) + "</span>" +
                priceCell(h.price, h, "each") +
                priceCell(Number(h.price || 0) * Number(h.amount || 0), h,
                  "total") + "<span>" +
                esc(unitLabel(currencyOf(h))) + "</span><span></span></div>";
            }).join("") + "</div>"
          : empty("No trades yet", "Your buys and sales on this server " +
              "will appear here, each in its own currency.");
      }
      q("content").innerHTML = html;
      renderPager();
      syncRail();
      chips();
    }
    function renderPager() {
      var show = ["browse", "orders", "claims", "history"]
        .indexOf(state.tab) >= 0 && state.pages > 1;
      q("pager").innerHTML = show
        ? '<button type="button" data-page="prev"' +
          (state.page <= 1 ? " disabled" : "") + ">← Previous</button>" +
          "<span>Page " + state.page + " of " + state.pages + " · " +
          fmt(state.total) + " result(s)</span>" +
          '<button type="button" data-page="next"' +
          (state.page >= state.pages ? " disabled" : "") + ">Next →</button>"
        : (state.tab === "browse" || state.tab === "orders"
            ? "<span>" + fmt(state.total) + " active " +
              (state.tab === "browse" ? "listing(s)" : "buy order(s)") +
              ". Prices sort inside each currency only.</span>" : "");
    }
    function renderSell() {
      var p = state.publish;
      var units = [['zeny', "Zeny"]].concat(state.currencies
        .filter(function (c) { return c.id !== "zeny" && c.id !== "barter"; })
        .map(function (c) { return [c.id, c.label || c.id]; }));
      var result = p.error
        ? '<p class="fmui-msg err">' + esc(p.error) + "</p>"
        : p.result
          ? '<div class="fmui-kv">' +
            "<div><span>Total</span>" + esc(priceText(p.result.total,
              { currency: p.result.currency })) + "</div>" +
            "<div><span>Sale tax (" + esc(p.result.taxPercent) + "%)</span>" +
            esc(priceText(p.result.tax, { currency: p.result.currency })) +
            "</div><div><span>You receive</span>" +
            esc(priceText(p.result.proceeds,
              { currency: p.result.currency })) + "</div>" +
            "<div><span>Duration</span>" + esc(p.result.durationDays) +
            " days, expires " + esc(dateText(p.result.expiresAt)) +
            "</div></div>"
          : '<p>Preview the authoritative fee before you publish. ' +
            "The server recomputes it at trade time.</p>";
      q("content").innerHTML =
        '<div class="fmui-publish"><div class="fmui-panel">' +
        "<h4>Publish a listing</h4>" +
        "<p>Publishing takes the item out of a live inventory, so it " +
        "happens in game — the same storefront you see here. Open " +
        '<span class="fmui-mono">/ah</span> or <span class="fmui-mono">' +
        "@ah list</span>, pick the item, quantity, price unit and unit " +
        "price. Buy orders, selling into an order and collecting " +
        "claims are in game too; nothing is faked here.</p>" +
        "<p>One storefront per account, up to 20 listings and 20 buy " +
        "orders, 7 days each. Bound/NoTrade items stay bound except " +
        "Auction House currencies moving through escrow.</p></div>" +
        '<div class="fmui-panel"><h4>Fee preview</h4>' +
        '<label>Price unit<select data-f="pub-currency">' +
        units.map(function (u) {
          return '<option value="' + esc(u[0]) + '"' +
            (p.currency === u[0] ? " selected" : "") + ">" +
            esc(u[1]) + "</option>";
        }).join("") + "</select></label>" +
        '<div class="row2" style="display:grid;grid-template-columns:1fr 1fr;gap:8px">' +
        '<label>Unit price<input data-f="pub-price" type="number" min="1" value="' +
        esc(p.price) + '"></label>' +
        '<label>Quantity<input data-f="pub-qty" type="number" min="1" value="' +
        esc(p.quantity) + '"></label></div>' +
        '<button type="button" data-f="pub-preview">Preview fee</button>' +
        result + "</div></div>";
      q("pager").innerHTML = "";
      syncRail();
      chips();
    }
    function renderDetail() {
      var d = state.detail;
      if (!d) { q("detail").innerHTML = ""; return; }
      var row = d.row, kind = d.kind;
      var c = currencyOf(row);
      var qtyId = "detail-qty";
      var actions = "";
      if (row.mine && kind === "listing") {
        actions = '<button type="button" data-act="cancel_listing" ' +
          'data-id="' + row.id + '">' +
          (state.confirmKey === "cancel_listing-" + row.id
            ? "Confirm cancel — items return to Claims"
            : "Cancel listing") + "</button>";
      } else if (row.mine && kind === "order") {
        actions = webBuy(row)
          ? '<button type="button" data-act="cancel_order" data-id="' +
            row.id + '">' +
            (state.confirmKey === "cancel_order-" + row.id
              ? "Confirm cancel — escrow returns to Claims"
              : "Cancel buy order") + "</button>"
          : "<span>Cancel in game: <span class=\"fmui-mono\">@ah orders</span> " +
            "(escrow is " + esc(unitLabel(c)) + ")</span>";
      } else if (kind === "listing" && webBuy(row)) {
        var payer = state.characters.filter(function (ch) {
          return String(ch.charId != null ? ch.charId : ch.id) ===
            String(state.payer) && !ch.online;
        })[0];
        actions = '<label>Quantity<input id="' + qtyId +
          '" type="number" min="1" max="' + row.amount + '" value="1"></label>' +
          '<button type="button" class="fmui-buy' +
          (state.confirmKey === "buy-" + row.id ? " confirm" : "") +
          '" data-act="buy" data-id="' + row.id + '"' +
          (payer ? "" : " disabled") + ">" +
          (state.confirmKey === "buy-" + row.id
            ? "Confirm buy" : "Buy with zeny") + "</button>" +
          (payer
            ? "<span>Paid by " + esc(payer.name) +
              " (offline). The item waits under Claims.</span>"
            : "<span>Choose an offline paying character above, or buy " +
              "in game with <span class=\"fmui-mono\">@ah</span>.</span>");
      } else if (kind === "listing") {
        actions = "<span>Buy in game: <span class=\"fmui-mono\">@ah</span> — " +
          esc(unitLabel(c)) + " is checked against your live inventory " +
          "and balance there. Website/launcher buying is zeny-only.</span>";
      } else {
        actions = "<span>Sell into it in game: " +
          "<span class=\"fmui-mono\">@ah orders</span>.</span>";
      }
      q("detail").innerHTML =
        '<div class="fmui-detail"><h4>' + esc(itemTitle(row)) +
        " × " + fmt(row.amount) + "</h4>" +
        '<div class="fmui-kv">' +
        "<div><span>Unit price</span>" + esc(priceText(row.price, row)) + "</div>" +
        "<div><span>Total</span>" +
        esc(priceText(Number(row.price || 0) * Number(row.amount || 0), row)) +
        "</div><div><span>Currency</span>" + esc(unitLabel(c)) + "</div>" +
        "<div><span>" + (kind === "order" ? "Buyer" : "Seller") + "</span>" +
        esc(kind === "order" ? (row.buyerName || "") : (row.sellerName || "")) +
        "</div><div><span>Expires</span>" + esc(dateText(row.expiresAt)) +
        "</div><div><span>Properties</span>" +
        esc(propsText(row) || "—") + "</div>" +
        (d.preview
          ? "<div><span>Sale tax</span>" +
            esc(priceText(d.preview.tax, row)) + " (" +
            esc(d.preview.taxPercent) + "%, paid by seller)</div>" +
            "<div><span>Seller receives</span>" +
            esc(priceText(d.preview.proceeds, row)) + "</div>"
          : "") +
        '</div><div class="fmui-actions">' + actions +
        '<button type="button" data-f="detail-close">Close</button>' +
        "</div></div>";
    }
    function load() {
      syncHead();
      syncRail();
      chips();
      if (state.tab === "sell") { renderSell(); return Promise.resolve(); }
      q("content").innerHTML = empty("Loading…", "Reading the market " +
        "for " + (host.realmLabel ? host.realmLabel() : "this realm") + ".");
      return host.load(state.tab, params()).then(function (body) {
        if (body && body.currencies) state.currencies = body.currencies;
        renderBody(body || {});
        renderDetail();
      }).catch(function (e) {
        q("content").innerHTML = empty("Auction House unavailable",
          (e && e.message) || "Try Refresh in a moment. Trading still " +
          "works in game with @ah.");
        message((e && e.message) || "Auction House unavailable.", true);
      });
    }
    function loadSide() {
      host.load("characters", {}).then(function (body) {
        state.characters = (body && body.characters) || [];
        syncHead();
        renderDetail();
      }).catch(function () {});
      host.load("categories", state.currency
        ? { currency: state.currency } : {}).then(function (body) {
        if (body && body.currencies) state.currencies = body.currencies;
        if (body && body.categories) {
          state.categoryCounts = {};
          body.categories.forEach(function (c) {
            if (c && c.id && c.count != null)
              state.categoryCounts[c.id] = c.count;
          });
        }
        extendCurrencies(body);
        syncRail();
        if (state.tab === "sell") renderSell();
      }).catch(function () {});
      host.load("claims", { page: 1, limit: 1 }).then(function (body) {
        if (body && body.total != null) {
          state.claimsTotal = Number(body.total);
          syncRail();
        }
      }).catch(function () {});
    }
    function refresh() {
      state.detail = null;
      state.selected = null;
      state.confirmKey = null;
      renderDetail();
      loadSide();
      return load();
    }
    function readFilters() {
      state.q = q("q").value.trim();
      state.currency = q("currency").value;
      state.sort = q("sort").value;
      state.minPrice = q("minPrice").value;
      state.maxPrice = q("maxPrice").value;
      state.refineMin = q("refineMin").value;
      state.refineMax = q("refineMax").value;
      state.cards = q("cards").value;
      state.cardId = q("cardId").value;
      state.slotsMin = q("slotsMin").value;
      state.levelMax = q("levelMax").value;
      if ((state.minPrice !== "" || state.maxPrice !== "") &&
          !exactCurrency()) {
        message("A price range needs one exact unit — pick e.g. Zeny " +
          "or a single coin, not a family.", true);
        return false;
      }
      if (state.minPrice !== "" && state.maxPrice !== "" &&
          Number(state.minPrice) > Number(state.maxPrice)) {
        message("Min price is above max price.", true);
        return false;
      }
      return true;
    }
    function clearFilters() {
      state.q = ""; state.currency = ""; state.category = "all";
      state.minPrice = state.maxPrice = state.refineMin = "";
      state.refineMax = state.cardId = state.slotsMin = "";
      state.levelMax = ""; state.cards = "any"; state.page = 1;
      ["q", "minPrice", "maxPrice", "refineMin", "refineMax", "cardId",
        "slotsMin", "levelMax"].forEach(function (f) { q(f).value = ""; });
      q("currency").value = ""; q("cards").value = "any";
    }

    el.addEventListener("click", function (event) {
      var t = event.target;
      var tabBtn = t.closest("[data-tab]");
      var catBtn = t.closest("[data-cat]");
      var chipBtn = t.closest("[data-chip]");
      var pageBtn = t.closest("[data-page]");
      var detailBtn = t.closest("[data-detail]");
      var actBtn = t.closest("[data-act]");
      if (tabBtn) {
        state.tab = tabBtn.dataset.tab;
        state.page = 1; state.detail = null; state.selected = null;
        state.confirmKey = null; message("");
        if (state.tab === "orders" && state.sort === "price_asc")
          state.sort = q("sort").value = "price_desc";
        if (state.tab === "browse" && state.sort === "price_desc")
          state.sort = q("sort").value = "price_asc";
        renderDetail();
        load();
        return;
      }
      if (catBtn) {
        state.category = catBtn.dataset.cat;
        state.page = 1;
        load();
        return;
      }
      if (chipBtn) {
        var key = chipBtn.dataset.chip;
        if (key === "category") state.category = "all";
        else if (key === "cards") { state.cards = "any"; q("cards").value = "any"; }
        else {
          state[key] = "";
          var input = q(key);
          if (input) input.value = "";
        }
        state.page = 1;
        load();
        return;
      }
      if (pageBtn && !pageBtn.disabled) {
        state.page += pageBtn.dataset.page === "next" ? 1 : -1;
        if (state.page < 1) state.page = 1;
        load();
        return;
      }
      if (detailBtn) {
        var parts = detailBtn.dataset.detail.split(":");
        var kind = parts[0], id = parts[1];
        state.selected = { kind: kind, id: id };
        state.confirmKey = null;
        if (state.body) renderBody(state.body);
        host.load(kind === "order" ? "order_detail" : "detail", { id: id })
          .then(function (body) {
            var row = (body && (body.item || body.listing || body.order)) ||
              null;
            if (!row) throw new Error("That entry is gone. Refreshing.");
            state.detail = { kind: kind, row: row,
              preview: body.preview || null };
            renderDetail();
            if (!state.detail.preview) {
              host.load("preview", { currency: currencyOf(row).id,
                price: row.price, quantity: row.amount })
                .then(function (pv) {
                  if (state.detail && String(state.detail.row.id) ===
                      String(row.id)) {
                    state.detail.preview = pv;
                    renderDetail();
                  }
                }).catch(function () {});
            }
          }).catch(function (e) {
            message((e && e.message) || "That entry is gone.", true);
            load();
          });
        return;
      }
      if (actBtn && !actBtn.disabled) {
        var action = actBtn.dataset.act;
        var actId = actBtn.dataset.id;
        var key2 = action + "-" + actId;
        if (state.confirmKey !== key2) {
          state.confirmKey = key2;
          renderDetail();
          return;
        }
        state.confirmKey = null;
        var qtyInput = el.querySelector("#detail-qty");
        var quantity = qtyInput ? Number(qtyInput.value) : 1;
        if (action === "buy" &&
            (!Number.isInteger(quantity) || quantity < 1)) {
          message("Choose a valid quantity.", true);
          return;
        }
        actBtn.disabled = true;
        host.act(action, { id: Number(actId), charId: Number(state.payer),
          quantity: quantity,
          currency: state.detail ? currencyOf(state.detail.row).id : "zeny" })
          .then(function (result) {
            message((result && result.message) || "Done.");
            state.detail = null; state.selected = null;
            renderDetail();
            loadSide();
            load();
          }).catch(function (e) {
            message((e && e.message) ||
              "That trade did not happen. Nothing was changed.", true);
            load();
          });
        return;
      }
      if (t.closest('[data-f="refresh"]')) { message(""); refresh(); }
      else if (t.closest('[data-f="full"]')) {
        var full = el.classList.toggle("fmui-full");
        q("full").setAttribute("aria-pressed", String(full));
        q("full").textContent = full ? "Exit full screen" : "Full screen";
      } else if (t.closest('[data-f="apply"]')) {
        if (readFilters()) { state.page = 1; message(""); load(); }
      } else if (t.closest('[data-f="clear"]')) {
        clearFilters(); message(""); load();
      } else if (t.closest('[data-f="detail-close"]')) {
        state.detail = null; state.selected = null;
        renderDetail();
        if (state.body) renderBody(state.body);
      } else if (t.closest('[data-f="pub-preview"]')) {
        state.publish.currency = q("pub-currency").value;
        state.publish.price = q("pub-price").value;
        state.publish.quantity = q("pub-qty").value;
        host.load("preview", { currency: state.publish.currency,
          price: state.publish.price, quantity: state.publish.quantity })
          .then(function (body) {
            state.publish.result = body;
            state.publish.error = "";
            renderSell();
          }).catch(function (e) {
            state.publish.result = null;
            state.publish.error = (e && e.message) ||
              "That price/quantity cannot trade in this unit.";
            renderSell();
          });
      }
    });
    el.addEventListener("change", function (event) {
      if (event.target === q("payer")) {
        state.payer = q("payer").value;
        renderDetail();
      } else if (event.target === q("currency")) {
        state.currency = q("currency").value;
        syncRail();
        loadSide();
        if (readFilters()) { state.page = 1; load(); }
      } else if (event.target === q("sort")) {
        state.sort = q("sort").value;
        state.page = 1;
        load();
      }
    });
    q("search-form").addEventListener("submit", function (event) {
      event.preventDefault();
      if (state.tab !== "browse" && state.tab !== "orders")
        state.tab = "browse";
      if (readFilters()) { state.page = 1; message(""); load(); }
    });
    el.addEventListener("keydown", function (event) {
      if (event.key === "Escape") {
        if (el.classList.contains("fmui-full")) {
          el.classList.remove("fmui-full");
          q("full").setAttribute("aria-pressed", "false");
          q("full").textContent = "Full screen";
        } else if (state.detail) {
          state.detail = null; state.selected = null;
          renderDetail();
        }
      }
    });

    syncHead();
    syncRail();
    loadSide();
    load();
    return { refresh: refresh, load: load };
  }

  global.FriheimMarketUI = { mount: mount, categories: CATEGORIES,
    sections: SECTIONS };
})(typeof window !== "undefined" ? window : globalThis);
