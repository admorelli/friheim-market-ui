//! Friheim Auction House plugin (client side).
//!
//! The Auction House replaces alt vending: one storefront per account,
//! fixed-price listings, buy orders with escrow, offline sales, claims
//! and history. All rules live on the server
//! (`npc/custom/friheim/auction_house.txt` in friheim-server); this crate
//! only turns window actions into intent lines for the graphical window
//! protocol (CZ 0x0F01 intent / ZC 0x0F02 BEGIN/ROW/END data). The
//! shipped client window (`src/ui/auction.rs` in friheim-client) mirrors
//! these actions; `/ah` and `/auction` open it. Nothing goes through chat.
//!
//! Multiple currencies (the full contract is
//! `docs/auction-house-currencies.md`, mirroring the deployed server):
//! a listing, buy order or claim is priced in ONE currency — zeny, an
//! episode coin/token or other valuable as an item currency
//! (`blacksmith_blessing`, `mora_coin`, …), any stackable item as
//! `barter_<item id>`, earned credits (gameplay only, never bought), or
//! cosmetic credits (separate balance, costume items only). Currencies
//! never convert into each other: no exchange rate, no combined total,
//! and price sorting groups by currency. The `currencies` intent answers
//! the catalogue plus this player's balance per currency; until that
//! snapshot arrives only zeny intents (the exact v1 lines) may be sent.

/// One currency in the server catalogue (`friheim_ah_currency`), plus
/// the client-side `barter` pseudo-entry. Built-ins below mirror the
/// seeded catalogue as a display fallback; the server's `currencies`
/// snapshot is the authority on label, kind, backing item, enabled,
/// tax, max price and balance, so a new catalogue row (a new episode
/// token) needs no client patch.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Currency {
    /// Catalogue code (`zeny`, `mora_coin`, `earned_credit`, …), at
    /// most 32 characters; `barter` for the pseudo-entry.
    pub code: String,
    pub label: String,
    /// zeny | item | earned_credit | cosmetic_credit | barter
    pub kind: String,
    /// Backing item for item currencies; 0 for zeny/credits/barter.
    pub item_id: u32,
    /// Server-sent balance; `None` = unknown, never a guessed zero.
    pub balance: Option<u64>,
    /// The server advertised this currency as accepted in its
    /// `currencies` snapshot. Only zeny starts so.
    pub enabled: bool,
    /// Sale tax in this currency, in percent (seller-paid sink).
    pub tax_percent: u32,
    /// Highest price per unit the server accepts in this currency.
    pub max_price: u64,
}

impl Currency {
    fn builtin(
        code: &str,
        label: &str,
        kind: &str,
        item_id: u32,
        tax_percent: u32,
        max_price: u64,
    ) -> Self {
        Self {
            code: code.to_owned(),
            label: label.to_owned(),
            kind: kind.to_owned(),
            item_id,
            balance: None,
            enabled: code == "zeny",
            tax_percent,
            max_price,
        }
    }

    /// Parse one catalogue row of the `currencies` answer:
    /// `ROW currency <code> <item_id> <label> <enabled> <tax_percent>
    /// <kind> <max_price>` (tab-separated). Balance arrives on its own
    /// row (see [`Balance::parse_row`]), so it starts unknown here.
    pub fn parse_row(line: &str) -> Option<Self> {
        let fields: Vec<&str> = line.split('\t').collect();
        if fields.len() < 9 || fields[0] != "ROW" || fields[1] != "currency" {
            return None;
        }
        let code = fields[2].trim();
        if code.is_empty() || code.len() > 32 {
            return None;
        }
        Some(Self {
            code: code.to_owned(),
            item_id: fields[3].parse().unwrap_or(0),
            label: fields[4].chars().take(48).collect(),
            enabled: fields[5] != "0",
            tax_percent: fields[6].parse().unwrap_or(0),
            kind: fields[7].trim().to_owned(),
            max_price: fields[8].parse().unwrap_or(0),
            balance: None,
        })
    }
}

/// This player's balance in one currency, from the `currencies` answer:
/// `ROW balance <code> <item_id> <label> <amount> 0 <kind> 0`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Balance {
    pub code: String,
    pub item_id: u32,
    pub label: String,
    pub amount: u64,
    pub kind: String,
}

impl Balance {
    pub fn parse_row(line: &str) -> Option<Self> {
        let fields: Vec<&str> = line.split('\t').collect();
        if fields.len() < 9 || fields[0] != "ROW" || fields[1] != "balance" {
            return None;
        }
        let code = fields[2].trim();
        if code.is_empty() || code.len() > 32 {
            return None;
        }
        Some(Self {
            code: code.to_owned(),
            item_id: fields[3].parse().unwrap_or(0),
            label: fields[4].chars().take(48).collect(),
            amount: fields[5].parse().unwrap_or(0),
            kind: fields[7].trim().to_owned(),
        })
    }
}

/// The built-in catalogue, in the server's seeded sort order; item IDs
/// and caps from `friheim_ah_currency`'s seed rows. Mirrors the client
/// window. The `barter` pseudo-entry is last: it has no catalogue row,
/// the seller/buyer names the item and the code sent is
/// `barter_<item id>` (server-validated, 5% tax, max price 100,000).
pub fn builtin_currencies() -> Vec<Currency> {
    [
        ("zeny", "Zeny", "zeny", 0, 5, 500_000_000),
        (
            "blacksmith_blessing",
            "Blacksmith Blessing",
            "item",
            6635,
            5,
            10_000,
        ),
        ("mora_coin", "Mora Coin", "item", 6380, 5, 100_000),
        ("manuk_coin", "Manuk Coin", "item", 6080, 5, 100_000),
        ("splendide_coin", "Splendide Coin", "item", 6081, 5, 100_000),
        (
            "eden_merit_badge",
            "Eden Merit Badge",
            "item",
            6495,
            5,
            100_000,
        ),
        ("kvm_badge", "KVM Badge", "item", 6376, 5, 100_000),
        ("war_badge", "War Badge", "item", 7773, 5, 100_000),
        (
            "geffen_magic_coin",
            "Geffen Magic Coin",
            "item",
            6671,
            5,
            100_000,
        ),
        ("gray_shard", "Gray Shard", "item", 6672, 5, 100_000),
        (
            "temporal_crystal",
            "Temporal Crystal",
            "item",
            6607,
            5,
            100_000,
        ),
        ("bloody_coin", "Bloody Coin", "item", 7642, 5, 100_000),
        (
            "earned_credit",
            "Earned Credits",
            "earned_credit",
            0,
            5,
            1_000_000,
        ),
        (
            "cosmetic_credit",
            "Cosmetic Credits",
            "cosmetic_credit",
            0,
            0,
            1_000_000,
        ),
        ("barter", "Barter (name an item)", "barter", 0, 5, 100_000),
    ]
    .into_iter()
    .map(|(code, label, kind, item_id, tax_percent, max_price)| {
        Currency::builtin(code, label, kind, item_id, tax_percent, max_price)
    })
    .collect()
}

/// How a new listing / buy order is priced. `Zeny` keeps the exact v1
/// intent (absent code defaults to zeny server-side); any other
/// currency appends one trailing `\t<currency_code>` and must only be
/// built for a server-enabled currency (the window enforces that; the
/// server re-validates regardless).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Payment {
    Zeny,
    Currency { code: String },
}

impl Payment {
    /// Price in any stackable item: the dynamic `barter_<item id>` code.
    pub fn barter(item_id: u32) -> Self {
        Payment::Currency {
            code: format!("barter_{item_id}"),
        }
    }

    fn tail(&self) -> String {
        match self {
            Payment::Zeny => String::new(),
            Payment::Currency { code } => format!("\t{code}"),
        }
    }
}

/// One server snapshot row: the v1 fields plus the appended currency
/// tail `currency_code currency_item_id` (absent = zeny, old rows).
/// Catalogue and balance rows of the `currencies` answer are not rows
/// in this sense; see [`Currency::parse_row`] / [`Balance::parse_row`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Row {
    pub kind: String,
    pub id: u64,
    pub item_id: u32,
    pub name: String,
    pub amount: u64,
    /// Per listed unit, in `currency_code` units (claims: total).
    pub price: u64,
    pub extra: String,
    pub refine: u32,
    pub currency_code: String,
    pub currency_item_id: u32,
}

impl Row {
    pub fn parse_line(line: &str) -> Option<Self> {
        let fields: Vec<&str> = line.split('\t').collect();
        if fields.len() < 9
            || fields[0] != "ROW"
            || fields[1] == "currency"
            || fields[1] == "balance"
        {
            return None;
        }
        Some(Self {
            kind: fields[1].to_owned(),
            id: fields[2].parse().ok()?,
            item_id: fields[3].parse().ok()?,
            name: fields[4].to_owned(),
            amount: fields[5].parse().unwrap_or(0),
            price: fields[6].parse().unwrap_or(0),
            extra: fields[7].to_owned(),
            refine: fields[8].parse().unwrap_or(0),
            currency_code: fields
                .get(9)
                .filter(|code| !code.is_empty())
                .map_or_else(|| "zeny".to_owned(), |code| (*code).to_owned()),
            currency_item_id: fields
                .get(10)
                .and_then(|item| item.parse().ok())
                .unwrap_or(0),
        })
    }

    /// The price with its currency always named ("500z", "3 x Mora
    /// Coin", "2 x item 12103" for barter): a bare number would imply
    /// zeny and a conversion that does not exist.
    pub fn price_label(&self, currencies: &[Currency]) -> String {
        if self.price == 0 {
            return String::new();
        }
        if self.currency_code == "zeny" {
            return format!("{}z", self.price);
        }
        let name = match self.currency_code.as_str() {
            "earned_credit" => "Earned Credits".to_owned(),
            "cosmetic_credit" => "Cosmetic Credits".to_owned(),
            code if code.starts_with("barter_") => format!("item {}", self.currency_item_id),
            code => currencies
                .iter()
                .find(|currency| currency.code == code)
                .map_or_else(|| code.to_owned(), |currency| currency.label.clone()),
        };
        format!("{} x {}", self.price, name)
    }
}

/// Honest price order: group by currency (first-seen group order),
/// compare amounts only inside a group. There is no cross-currency
/// ranking, because no exchange rate exists.
pub fn sort_price_grouped(rows: &mut [Row], low_first: bool) {
    let mut groups: Vec<String> = Vec::new();
    for row in rows.iter() {
        if !groups.contains(&row.currency_code) {
            groups.push(row.currency_code.clone());
        }
    }
    let rank = |row: &Row| {
        groups
            .iter()
            .position(|code| code == &row.currency_code)
            .unwrap_or(usize::MAX)
    };
    rows.sort_by(|a, b| {
        rank(a)
            .cmp(&rank(b))
            .then_with(|| match (a.price == 0, b.price == 0) {
                (true, true) => std::cmp::Ordering::Equal,
                (true, false) => std::cmp::Ordering::Greater,
                (false, true) => std::cmp::Ordering::Less,
                (false, false) if low_first => a.price.cmp(&b.price),
                (false, false) => b.price.cmp(&a.price),
            })
    });
}

/// Window actions, as intents. IDs and quantities are requests, never
/// facts: the server re-validates ownership, stock, payment and limits.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Action {
    Open,
    Search(String),
    Sell,
    Orders,
    Mine,
    Claims,
    History,
    /// The currency catalogue + balances snapshot for the picker.
    Currencies,
    /// Buy `qty` units of a listing (priced in the listing's own
    /// currency; the server knows it, so the intent needs no code).
    Buy {
        listing_id: u64,
        qty: u64,
    },
    /// List `qty` units of an inventory entry at `price` per unit,
    /// priced as `payment` says.
    List {
        inventory_index: u64,
        qty: u64,
        price: u64,
        payment: Payment,
    },
    /// Create a buy order (payment escrowed by the server).
    OrderCreate {
        item_id: u32,
        qty: u64,
        price: u64,
        payment: Payment,
    },
    /// Sell `qty` units into someone else's buy order.
    OrderSell {
        order_id: u64,
        qty: u64,
    },
    /// Cancel one of your buy orders (escrow returns under Claims).
    OrderCancel {
        order_id: u64,
    },
    /// Cancel one of your listings (items return under Claims).
    Cancel {
        listing_id: u64,
    },
    /// Claim one proceeds/return entry (in its own currency).
    Claim {
        claim_id: u64,
    },
    ClaimAll,
}

impl Action {
    /// The tab-separated intent line for CZ 0x0F01. Search terms are
    /// trimmed and capped; the server re-validates everything regardless.
    pub fn intent_line(&self) -> String {
        match self {
            Action::Open => "open".to_owned(),
            Action::Search(term) => {
                let term: String = term
                    .trim()
                    .chars()
                    .filter(|c| *c != '\t')
                    .take(48)
                    .collect();
                if term.is_empty() {
                    "browse".to_owned()
                } else {
                    format!("browse\t{term}")
                }
            }
            Action::Sell => "sell".to_owned(),
            Action::Orders => "orders".to_owned(),
            Action::Mine => "mine".to_owned(),
            Action::Claims => "claims".to_owned(),
            Action::History => "history".to_owned(),
            Action::Currencies => "currencies".to_owned(),
            Action::Buy { listing_id, qty } => format!("buy\t{listing_id}\t{qty}"),
            Action::List {
                inventory_index,
                qty,
                price,
                payment,
            } => format!("list\t{inventory_index}\t{qty}\t{price}{}", payment.tail()),
            Action::OrderCreate {
                item_id,
                qty,
                price,
                payment,
            } => format!("order_create\t{item_id}\t{qty}\t{price}{}", payment.tail()),
            Action::OrderSell { order_id, qty } => format!("order_sell\t{order_id}\t{qty}"),
            Action::OrderCancel { order_id } => format!("order_cancel\t{order_id}"),
            Action::Cancel { listing_id } => format!("cancel\t{listing_id}"),
            Action::Claim { claim_id } => format!("claim\t{claim_id}"),
            Action::ClaimAll => "claim_all".to_owned(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn actions_map_to_window_intents() {
        assert_eq!(Action::Open.intent_line(), "open");
        assert_eq!(
            Action::Search(" Poring Card ".into()).intent_line(),
            "browse\tPoring Card"
        );
        assert_eq!(Action::Search("  ".into()).intent_line(), "browse");
        assert_eq!(Action::Claims.intent_line(), "claims");
        assert_eq!(Action::Currencies.intent_line(), "currencies");
        assert_eq!(
            Action::Buy {
                listing_id: 7,
                qty: 3
            }
            .intent_line(),
            "buy\t7\t3"
        );
        // Zeny keeps the exact v1 lines.
        assert_eq!(
            Action::List {
                inventory_index: 5,
                qty: 10,
                price: 250,
                payment: Payment::Zeny
            }
            .intent_line(),
            "list\t5\t10\t250"
        );
        assert_eq!(
            Action::OrderCreate {
                item_id: 909,
                qty: 4,
                price: 300,
                payment: Payment::Zeny
            }
            .intent_line(),
            "order_create\t909\t4\t300"
        );
        assert_eq!(
            Action::OrderSell {
                order_id: 9,
                qty: 2
            }
            .intent_line(),
            "order_sell\t9\t2"
        );
        assert_eq!(
            Action::OrderCancel { order_id: 6 }.intent_line(),
            "order_cancel\t6"
        );
        assert_eq!(Action::Cancel { listing_id: 3 }.intent_line(), "cancel\t3");
        assert_eq!(Action::Claim { claim_id: 4 }.intent_line(), "claim\t4");
        assert_eq!(Action::ClaimAll.intent_line(), "claim_all");
    }

    #[test]
    fn non_zeny_payments_append_only_the_currency_code() {
        // One optional trailing currency_code — no item ID field.
        let mora = Payment::Currency {
            code: "mora_coin".into(),
        };
        assert_eq!(
            Action::List {
                inventory_index: 5,
                qty: 10,
                price: 3,
                payment: mora
            }
            .intent_line(),
            "list\t5\t10\t3\tmora_coin"
        );
        assert_eq!(
            Action::OrderCreate {
                item_id: 4001,
                qty: 1,
                price: 2,
                payment: Payment::barter(12103)
            }
            .intent_line(),
            "order_create\t4001\t1\t2\tbarter_12103"
        );
        let blessing = Payment::Currency {
            code: "blacksmith_blessing".into(),
        };
        assert_eq!(
            Action::OrderCreate {
                item_id: 4001,
                qty: 1,
                price: 4,
                payment: blessing
            }
            .intent_line(),
            "order_create\t4001\t1\t4\tblacksmith_blessing"
        );
        let earned = Payment::Currency {
            code: "earned_credit".into(),
        };
        assert_eq!(
            Action::List {
                inventory_index: 5,
                qty: 1,
                price: 50,
                payment: earned
            }
            .intent_line(),
            "list\t5\t1\t50\tearned_credit"
        );
    }

    #[test]
    fn catalogue_and_currencies_snapshot_rows() {
        let currencies = builtin_currencies();
        assert!(
            currencies
                .iter()
                .find(|c| c.code == "zeny")
                .unwrap()
                .enabled
        );
        assert!(
            currencies
                .iter()
                .filter(|c| c.code != "zeny")
                .all(|c| !c.enabled),
            "only zeny is enabled until the server snapshot says so"
        );
        for code in [
            "earned_credit",
            "cosmetic_credit",
            "blacksmith_blessing",
            "barter",
            "mora_coin",
            "gray_shard",
            "bloody_coin",
        ] {
            assert!(
                currencies.iter().any(|c| c.code == code),
                "{code} in the built-in catalogue"
            );
        }
        // Exact backend rows (S_WCurrencies in the server script).
        let mora =
            Currency::parse_row("ROW\tcurrency\tmora_coin\t6380\tMora Coin\t1\t5\titem\t100000")
                .unwrap();
        assert_eq!(mora.label, "Mora Coin");
        assert_eq!(mora.item_id, 6380);
        assert!(mora.enabled);
        assert_eq!(mora.tax_percent, 5);
        assert_eq!(mora.kind, "item");
        assert_eq!(mora.max_price, 100000);
        assert_eq!(mora.balance, None, "balance is its own row");
        let balance =
            Balance::parse_row("ROW\tbalance\tmora_coin\t6380\tMora Coin\t42\t0\titem\t0").unwrap();
        assert_eq!(balance.code, "mora_coin");
        assert_eq!(balance.amount, 42);
        let cosmetic = Currency::parse_row(
            "ROW\tcurrency\tcosmetic_credit\t0\tCosmetic Credits\t1\t0\tcosmetic_credit\t1000000",
        )
        .unwrap();
        assert_eq!(cosmetic.tax_percent, 0);
        let disabled =
            Currency::parse_row("ROW\tcurrency\tgray_shard\t6672\tGray Shard\t0\t5\titem\t100000")
                .unwrap();
        assert!(!disabled.enabled);
        // Catalogue rows are not listing rows, and vice versa.
        assert!(
            Row::parse_line("ROW\tcurrency\tmora_coin\t6380\tMora Coin\t1\t5\titem\t100000")
                .is_none()
        );
        assert!(
            Currency::parse_row("ROW\tlisting\t1\t909\tJellopy\t10\t500\tA\t0\tzeny\t0").is_none()
        );
    }

    #[test]
    fn rows_name_their_currency_and_sort_grouped() {
        let currencies = builtin_currencies();
        let mut rows: Vec<Row> = [
            "ROW\tlisting\t1\t909\tJellopy\t10\t500\tA\t0",
            "ROW\tlisting\t2\t909\tJellopy\t10\t3\tB\t0\tmora_coin\t6380",
            "ROW\tlisting\t3\t909\tJellopy\t10\t100\tC\t0\tzeny\t0",
            "ROW\tlisting\t4\t909\tJellopy\t10\t1\tD\t0\tmora_coin\t6380",
            "ROW\tlisting\t5\t909\tJellopy\t10\t2\tE\t0\tbarter_12103\t12103",
            "ROW\tclaim_currency\t6\t6635\tBlacksmith Blessing\t1\t9\tSale\t0\tblacksmith_blessing\t6635",
        ]
        .iter()
        .map(|line| Row::parse_line(line).unwrap())
        .collect();
        assert_eq!(rows[0].currency_code, "zeny", "v1 rows are zeny");
        assert_eq!(rows[0].price_label(&currencies), "500z");
        assert_eq!(rows[1].price_label(&currencies), "3 x Mora Coin");
        assert_eq!(rows[4].price_label(&currencies), "2 x item 12103");
        assert_eq!(rows[5].price_label(&currencies), "9 x Blacksmith Blessing");
        sort_price_grouped(&mut rows, true);
        let ids: Vec<u64> = rows.iter().map(|row| row.id).collect();
        assert_eq!(
            ids,
            vec![3, 1, 4, 2, 5, 6],
            "grouped by currency, never converted"
        );
    }
}
