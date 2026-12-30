# Friheim Market UI — shared web component

Full-screen Auction House for the website panel and the launcher:
categories/filters rail on the left, results, detail and publish
preview on the right, multi-currency without conversion, empty
search browses everything.

- `friheim-market-ui.js` / `friheim-market-ui.css` are canonical
  here and vendored byte-for-byte into `friheim-site`
  (`src/lib/market-ui/`) and `friheim-launcher`
  (`rpatchur/assets/friheim-index.html`, between the
  `market-ui` markers). Change them here first, then re-vendor;
  verify with `sha256sum` on all three copies (the launcher copy
  is the inline block between the markers).
- Plain JavaScript/CSS, no build step, no framework, no
  Node/TypeScript. The host supplies transport only
  (`load(tab, params)` / `act(action, params)`); see the header
  comment in the JS for the contract.
- Rules rendered here are enforced by the server/API: price
  ranges and price sorts only compare inside one currency;
  website/launcher buying is zeny-only with an offline paying
  character; publishing, buy-order creation, selling into an
  order and collecting claims stay in game (`@ah`).
- No Gravity item names/icons: rows show item IDs and properties
  on the web; names are shown in game.

Prepared with AI assistance (Muse) and reviewed by the author.
