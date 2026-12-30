# Friheim Market UI

Auction House UI plugin for Friheim.

Status: intent actions implemented for the graphical Auction House
window protocol (CZ 0x0F01 intent / ZC 0x0F02 BEGIN/ROW/END data,
tab-separated, never chat), including the full-screen search
(categories/filters/detail/fee previews, Allan 2026-12-27). The
shipped window lives in friheim-client (`src/ui/auction.rs`); this
crate mirrors its actions as intents. The website panel and the
launcher render the shared web component in `web/` (rail left,
results/publish right), vendored byte-for-byte into friheim-site
and friheim-launcher — see `web/README.md`.

The Friheim Auction House replaces alt vending with one storefront per
account, offline sales and buy orders. Business rules remain
authoritative on the server (`npc/custom/friheim/auction_house.txt`):
every intent is re-validated for items, payment, escrow, fees and limits.

Listings, buy orders and claims are priced in one currency: zeny, an
episode coin/token or other valuable as an item currency
(`blacksmith_blessing`, `mora_coin`, …), any stackable item as
`barter_<item id>`, earned credits (gameplay only, never bought), or
cosmetic credits (separate balance, costume items only). Currencies
never convert into each other. The server's `currencies` snapshot
(catalogue + balances) is what enables a currency in the client;
until it arrives only zeny is sent. Contract:
`docs/auction-house-currencies.md`.

See the umbrella project: https://github.com/admorelli/friheim
