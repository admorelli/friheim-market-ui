# Auction House currencies — window protocol contract

Status: implemented on both sides. The server
(`npc/custom/friheim/auction_house.txt`, `OnAhWindow`, in
friheim-server) is authoritative and deployed multi-currency; the
client window (`src/ui/auction.rs` in friheim-client), this crate and
the friheim-ui-sdk types mirror the exact contract below. This doc
replaces the earlier client-only `auction-house-units.md` draft, whose
invented `UNIT` lines and `unit_id pay_item_id` tail never shipped
server-side — do not resurrect them.

## Rules

- A listing, buy order or claim is priced in **one** currency. There
  is no conversion, exchange rate, combined total or cross-currency
  price ranking anywhere; price sorting groups by currency and
  compares inside the group. The server already answers Browse
  grouped by `currency_code`, cheapest first, and Orders grouped by
  `currency_code`, highest first.
- The catalogue is the server table `friheim_ah_currency`
  (`code`, `kind`, `item_id`, `label`, `enabled`, `tax_percent`,
  `max_price`, `max_total`, `sort_order`): adding a row adds a
  currency, no client patch needed. Seeded codes: `zeny`;
  item currencies `blacksmith_blessing` (item 6635), `mora_coin`
  (6380), `manuk_coin` (6080), `splendide_coin` (6081),
  `eden_merit_badge` (6495), `kvm_badge` (6376), `war_badge` (7773),
  `geffen_magic_coin` (6671), `gray_shard` (6672),
  `temporal_crystal` (6607), `bloody_coin` (7642); `earned_credit`
  (earned through gameplay, never bought — no pay-to-win);
  `cosmetic_credit` (separate balance, costume items only, 0% tax).
  Kinds are exactly `zeny | item | earned_credit | cosmetic_credit`.
  Earned and cosmetic credits never convert into each other or zeny.
- Barter has no catalogue row: any plain stackable item is priced as
  the dynamic code `barter_<item id>`; the server validates the item
  (5% tax, max price 100,000, max total 30,000).
- Built-in client entries only mirror the seeded catalogue as a
  display fallback. Acceptance, balances, escrow, tax, caps and
  cosmetic-item validation are the server's; until its `currencies`
  snapshot arrives the client sends only zeny (the exact v1 lines)
  and refuses every other currency locally instead of silently
  pricing in zeny.

## Client → server (CZ 0x0F01 intents, tab-separated, never chat)

```
open | browse[<TAB>term] | sell | orders | mine | claims | history
currencies
buy<TAB>listing_id<TAB>qty
list<TAB>inv_idx<TAB>qty<TAB>price[<TAB>currency_code]
order_create<TAB>item_id<TAB>qty<TAB>price[<TAB>currency_code]
order_sell<TAB>order_id<TAB>qty | order_cancel<TAB>order_id
cancel<TAB>listing_id | claim<TAB>claim_id | claim_all
```

`currency_code` is optional and last; absent means `zeny`, so old
clients keep working. There is no item-ID field: the code alone
names the currency (`mora_coin`, `blacksmith_blessing`,
`earned_credit`, `barter_12103`, …). Acting on an existing row
(buy/order_sell/cancel/claim) needs no code — the server knows the
row's currency and re-validates payment, escrow and limits.

## Server → client (ZC 0x0F02 data lines)

```
BEGIN<TAB>tab<TAB>status
ROW<TAB>kind<TAB>id<TAB>item_id<TAB>name<TAB>amount<TAB>price<TAB>extra<TAB>refine[<TAB>currency_code<TAB>currency_item_id]
END
```

`price` is per unit of the listed item in `currency_code` units
(for claims, the total proceeds in that currency);
`currency_item_id` is the backing item (0 for zeny/credits, the
barter item for `barter_<item id>`). The tail is appended on
listing/order/myorder/mine/claim/history rows; `inv` rows and old
rows have no tail and read as zeny. Claim kinds are `claim_zeny`,
`claim_currency` (name = currency label, item_id =
currency_item_id, price = currency amount) and `claim_item`.

The `currencies` intent answers the catalogue plus this player's
balance per currency, for the picker:

```
BEGIN<TAB>currencies<TAB>status
ROW<TAB>currency<TAB>code<TAB>item_id<TAB>label<TAB>enabled<TAB>tax_percent<TAB>kind<TAB>max_price
ROW<TAB>balance<TAB>code<TAB>item_id<TAB>label<TAB>amount<TAB>0<TAB>kind<TAB>0
END
```

(one currency/balance pair per catalogue row, in catalogue sort
order; barter codes are not catalogue rows). The client opens this
snapshot when the currency/filter picker opens and applies it in
place: tab, rows, selection and the open picker survive it, a
currency the snapshot does not re-enable is not accepted, and
balances it does not restate are unknown again (shown as "—", never
a guessed zero). The picker shows kind, label, backing item,
balance and tax; choosing a currency states its tax and max price,
and a price over `max_price` is refused locally as UX (the server
re-validates regardless, including `max_total`, which the snapshot
does not carry).
