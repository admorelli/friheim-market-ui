# Friheim Market UI

Auction House UI plugin for Friheim.

Status: intent actions implemented for the graphical Auction House
window protocol v1 (CZ 0x0F01 intent / ZC 0x0F02 BEGIN/ROW/END data,
tab-separated, never chat). The shipped window lives in friheim-client
(`src/ui/auction.rs`); this crate mirrors its actions as intents.

The Friheim Auction House replaces alt vending with one storefront per
account, offline sales and buy orders. Business rules remain
authoritative on the server (`npc/custom/friheim/auction_house.txt`):
every intent is re-validated for items, zeny, escrow, fees and limits.

See the umbrella project: https://github.com/admorelli/friheim
