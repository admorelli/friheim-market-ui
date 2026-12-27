# Auction House payment units — protocol v2 contract

Status: client side implemented (friheim-client `src/ui/auction.rs`,
this crate, friheim-ui-sdk types). Server side **not yet**: the current
server (`npc/custom/friheim/auction_house.txt`, `OnAhWindow`) is zeny
only and sends no `UNIT` lines, so the window shows the full catalogue
but refuses to send any non-zeny listing/order until the server enables
that unit. Nothing breaks meanwhile: zeny intents are byte-for-byte the
v1 lines, and v1 rows (no unit tail) render as zeny.

## Rules the UI already enforces (server must enforce authoritatively)

- A listing, buy order or claim is priced in **one** unit. There is no
  conversion, exchange rate, combined total or cross-unit price ranking
  anywhere; price sorting groups by unit and compares inside the group.
- Units: `zeny`; episode coins/tokens (`manuk_coin`, `mora_coin`,
  `gray_shard`, …); other valuables (`blessings` = Blacksmith Blessing
  item 6635, `dead_branch`, badges, …); `barter` (seller/buyer names any
  item ID + quantity per unit); `credits_earned` (earned through
  gameplay, never bought — no pay-to-win); `credits_cosmetic` (separate
  balance, cosmetics only). Earned and cosmetic credits never convert
  into each other or into zeny.
- The catalogue is extensible server-side: a new episode token is a new
  `UNIT` line, no client patch needed. Built-in client entries are only
  a display fallback (labels/categories/item IDs); acceptance, balances,
  escrow, fees, limits and cosmetic-item validation are the server's.

## Server → client (ZC 0x0F02, tab-separated, never chat)

Existing v1 lines unchanged: `BEGIN <tab> <status>`, `ROW …`, `END`.

New, optional, may appear after `BEGIN` and before `ROW`s (the client
keeps the catalogue across snapshots, so sending on change also works):

```
UNIT <unit_id> <category> <label> <item_id|0> [balance|-1] [enabled 0|1]
```

- `category`: `currency | episode | valuable | barter | earned | cosmetic`
  (unknown categories render as "Unit" and still work).
- `item_id`: backing item for item-backed units, else 0.
- `balance`: the player's balance in that unit; `-1`/absent = unknown
  (shown as "—", never as zero).
- `enabled`: `0` advertises the unit but refuses new pricing in it;
  absent/`1` accepts. Sending a `UNIT` line at all is what enables a
  non-zeny unit in the client.

`ROW` gains an optional tail (absent = zeny, v1 behaviour):

```
ROW <kind> <id> <item_id> <name> <amount> <price> <extra> <refine> [<unit_id> <pay_item_id> <pay_name>]
```

`price` is per listed unit in `unit_id` units (for claims, the total
proceeds in that unit). `pay_name` is the display name of the payment
item (barter especially); the client falls back to the catalogue label,
then to the raw `unit_id` — a row in an unknown unit still renders
honestly and registers that unit as server-offered.

## Client → server (CZ 0x0F01 intents)

Unchanged v1 intents for zeny and for acting on existing rows (the
server knows a listing/order/claim's unit): `browse [term]`, `sell`,
`orders`, `mine`, `claims`, `history`, `buy <listing_id> <qty>`,
`order_sell <order_id> <qty>`, `order_cancel <order_id>`,
`cancel <listing_id>`, `claim <claim_id>`, `claim_all`.

Create intents gain a tail only for non-zeny payment:

```
list         <inv_idx> <qty> <price> [<unit_id> <pay_item_id>]
order_create <item_id> <qty> <price> [<unit_id> <pay_item_id>]
```

`pay_item_id` is the unit's backing item (e.g. `blessings 6635`,
`mora_coin 6380`), the named barter item for `barter`, or 0 for
credits. The client only sends the tail for a unit the server enabled
via `UNIT`; the server must still re-validate unit acceptance, backing
item, balance/escrow (item escrow for item-backed/barter payment,
credit balance for credits), cosmetic-only items for
`credits_cosmetic`, fees (state per unit — do not silently charge zeny
fees on non-zeny sales without saying so in the status line), limits
and expiry, and answer with a fresh snapshot + status as today.

## What the server still owes (backend front)

1. `UNIT` lines per snapshot (at least the enabled units + balances for
   `credits_earned`, `credits_cosmetic`, `blessings`).
2. Unit columns on listing/order/claim/history tables + escrow moves
   per unit (items for item-backed/barter, balances for credits).
3. `ROW` unit tail on every tab; claims/history keep their unit.
4. Cosmetic-only validation for `credits_cosmetic`; earned-credit
   grants stay gameplay-only (no purchase path, no conversion).
