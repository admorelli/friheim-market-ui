# Friheim Market UI

Auction House UI plugin for Friheim.

Status: intent actions implemented for the graphical Auction House
window protocol v1/v2 (CZ 0x0F01 intent / ZC 0x0F02 BEGIN/UNIT/ROW/END data,
tab-separated, never chat). The shipped window lives in friheim-client
(`src/ui/auction.rs`); this crate mirrors its actions as intents.

The Friheim Auction House replaces alt vending with one storefront per
account, offline sales and buy orders. Business rules remain
authoritative on the server (`npc/custom/friheim/auction_house.txt`):
every intent is re-validated for items, payment, escrow, fees and limits.

Listings, buy orders and claims can be priced in one payment unit:
zeny, episode coins/tokens, other valuables (Blessings included), a
named barter item, credits earned through gameplay, or separate
cosmetic credits. Units never convert into each other. The server
enables units with `UNIT` lines; until it does, only zeny is sent.
Contract: `docs/auction-house-units.md`.

See the umbrella project: https://github.com/admorelli/friheim
