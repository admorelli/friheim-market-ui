//! Friheim Auction House plugin (client side).
//!
//! The Auction House replaces alt vending: one storefront per account,
//! fixed-price listings, buy orders with escrow, offline sales, claims
//! and history. All rules live on the server
//! (`npc/custom/friheim/auction_house.txt` in friheim-server); this crate
//! only turns window actions into intent lines for the graphical window
//! protocol (CZ 0x0F01 intent / ZC 0x0F02 BEGIN/UNIT/ROW/END data). The
//! shipped client window (`src/ui/auction.rs` in friheim-client) mirrors
//! these actions; `/ah` and `/auction` open it. Nothing goes through chat.
//!
//! Multiple payment units (protocol v2, backwards compatible; the full
//! contract is `docs/auction-house-units.md`): a listing, buy order or
//! claim is priced in ONE unit — zeny, an episode coin/token, another
//! valuable (Blessings included), a named barter item, credits earned
//! through gameplay, or cosmetic credits (separate, cosmetics only).
//! Units never convert into each other: no exchange rate, no combined
//! total, and price sorting groups by unit. The server advertises the
//! units it accepts with `UNIT` lines; until it does, only zeny intents
//! (the exact v1 lines) may be sent.

/// One payment unit in the extensible catalogue. Built-ins below are the
/// display fallback; the server's `UNIT` lines add/rename/enable units
/// and carry balances, so new episode tokens need no client patch.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Unit {
    pub id: String,
    pub label: String,
    /// currency | episode | valuable | barter | earned | cosmetic
    pub category: String,
    /// Backing item for item-backed units; 0 for zeny/credits/barter.
    pub item_id: u32,
    /// Server-sent balance; `None` = unknown, never a guessed zero.
    pub balance: Option<u64>,
    /// The server advertised this unit as accepted. Only zeny starts so.
    pub enabled: bool,
}

impl Unit {
    fn builtin(id: &str, label: &str, category: &str, item_id: u32) -> Self {
        Self {
            id: id.to_owned(),
            label: label.to_owned(),
            category: category.to_owned(),
            item_id,
            balance: None,
            enabled: id == "zeny",
        }
    }

    /// Parse one server `UNIT` line:
    /// `UNIT id category label item_id [balance|-1] [enabled 0|1]`.
    pub fn parse_line(line: &str) -> Option<Self> {
        let fields: Vec<&str> = line.split('\t').collect();
        if fields.len() < 5 || fields[0] != "UNIT" || fields[1].is_empty() || fields[1].len() > 48 {
            return None;
        }
        Some(Self {
            id: fields[1].to_owned(),
            category: fields[2].trim().to_owned(),
            label: fields[3].chars().take(48).collect(),
            item_id: fields[4].parse().unwrap_or(0),
            balance: fields
                .get(5)
                .and_then(|value| value.parse::<i64>().ok())
                .filter(|value| *value >= 0)
                .map(|value| value as u64),
            enabled: fields.get(6).is_none_or(|value| *value != "0"),
        })
    }
}

/// The built-in catalogue; item IDs from the renewal item DB
/// (friheim-server `db/re/item_db_etc.yml`). Mirrors the client window.
pub fn builtin_units() -> Vec<Unit> {
    [
        ("zeny", "Zeny", "currency", 0),
        ("credits_earned", "Credits (earned in game)", "earned", 0),
        ("credits_cosmetic", "Cosmetic Credits", "cosmetic", 0),
        ("blessings", "Blessings", "valuable", 6635), // Blacksmith Blessing
        ("barter", "Barter (name an item)", "barter", 0),
        ("manuk_coin", "Manuk Coin", "episode", 6080),
        ("splendide_coin", "Splendide Coin", "episode", 6081),
        ("mora_coin", "Mora Coin", "episode", 6380),
        ("eden_merit_badge", "Eden Merit Badge", "episode", 6495),
        ("temporal_crystal", "Temporal Crystal", "episode", 6607),
        ("coagulated_spell", "Coagulated Spell", "episode", 6608),
        (
            "geffen_coin",
            "Geffen Coin (Magic Tournament)",
            "episode",
            6671,
        ),
        ("gray_shard", "Gray Shard", "episode", 6672),
        ("honor_token", "Honor Token", "episode", 6919),
        ("charleston_parts", "Charleston Parts", "episode", 6752),
        (
            "schwarz_honor_token",
            "Schwarz's Honor Token",
            "episode",
            25155,
        ),
        ("illusion_stone", "Illusion Stone", "episode", 25271),
        ("amethyst_fragment", "Amethyst Fragment", "episode", 1000405),
        ("snow_flower", "Snow Flower", "episode", 1000608),
        ("mithril_coin", "Mithril Coin", "valuable", 674),
        ("platinum_coin", "Platinum Coin", "valuable", 677),
        ("gold_coin", "Gold Coin", "valuable", 671),
        ("dead_branch", "Dead Branch", "valuable", 604),
        ("old_card_album", "Old Card Album", "valuable", 616),
        ("bloody_branch", "Bloody Branch", "valuable", 12103),
        ("valor_badge", "Valor Badge", "valuable", 7829),
        ("bravery_badge", "Bravery Badge", "valuable", 7828),
        ("kvm_badge", "KVM Badge", "valuable", 6376),
        ("war_badge", "War Badge", "valuable", 7773),
        ("siege_guild_coin", "Siege Guild Coin", "valuable", 6615),
        ("endless_tower_coin", "Endless Tower Coin", "valuable", 6368),
        ("arena_coin", "Arena Coin", "valuable", 6365),
        ("gvg_coin", "GvG Coin", "valuable", 6364),
    ]
    .into_iter()
    .map(|(id, label, category, item_id)| Unit::builtin(id, label, category, item_id))
    .collect()
}

/// How a new listing / buy order is priced. `Zeny` keeps the exact v1
/// intent; any other unit appends `\t<unit_id>\t<pay_item_id>` and must
/// only be built for a server-enabled unit (the window enforces that;
/// the server re-validates regardless).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Payment {
    Zeny,
    Unit { unit_id: String, pay_item_id: u32 },
}

impl Payment {
    fn tail(&self) -> String {
        match self {
            Payment::Zeny => String::new(),
            Payment::Unit {
                unit_id,
                pay_item_id,
            } => format!("\t{unit_id}\t{pay_item_id}"),
        }
    }
}

/// One server snapshot row (v1 fields + optional v2 unit tail).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Row {
    pub kind: String,
    pub id: u64,
    pub item_id: u32,
    pub name: String,
    pub amount: u64,
    /// Per listed unit, in `unit_id` units (claims: total proceeds).
    pub price: u64,
    pub extra: String,
    pub refine: u32,
    pub unit_id: String,
    pub pay_item_id: u32,
    pub pay_name: String,
}

impl Row {
    pub fn parse_line(line: &str) -> Option<Self> {
        let fields: Vec<&str> = line.split('\t').collect();
        if fields.len() < 9 || fields[0] != "ROW" {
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
            unit_id: fields
                .get(9)
                .filter(|unit| !unit.is_empty())
                .map_or_else(|| "zeny".to_owned(), |unit| (*unit).to_owned()),
            pay_item_id: fields
                .get(10)
                .and_then(|item| item.parse().ok())
                .unwrap_or(0),
            pay_name: fields
                .get(11)
                .map_or_else(String::new, |name| (*name).to_owned()),
        })
    }

    /// The price with its unit always named ("500z", "3 x Mora Coin"):
    /// a bare number would imply zeny and a conversion that does not exist.
    pub fn price_label(&self, units: &[Unit]) -> String {
        if self.price == 0 {
            return String::new();
        }
        if self.unit_id == "zeny" {
            return format!("{}z", self.price);
        }
        let name = if !self.pay_name.is_empty() {
            self.pay_name.clone()
        } else {
            match self.unit_id.as_str() {
                "credits_earned" => "Credits (earned)".to_owned(),
                "credits_cosmetic" => "Cosmetic Credits".to_owned(),
                _ => units
                    .iter()
                    .find(|unit| unit.id == self.unit_id)
                    .map_or_else(|| self.unit_id.clone(), |unit| unit.label.clone()),
            }
        };
        format!("{} x {}", self.price, name)
    }
}

/// Honest price order: group by unit (first-seen group order), compare
/// amounts only inside a group. There is no cross-unit ranking.
pub fn sort_price_grouped(rows: &mut [Row], low_first: bool) {
    let mut groups: Vec<String> = Vec::new();
    for row in rows.iter() {
        if !groups.contains(&row.unit_id) {
            groups.push(row.unit_id.clone());
        }
    }
    let rank = |row: &Row| {
        groups
            .iter()
            .position(|unit| unit == &row.unit_id)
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
    /// Buy `qty` units of a listing (priced in the listing's own unit;
    /// the server knows it, so the intent needs no unit field).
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
    /// Claim one proceeds/return entry (in its own unit).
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
    fn non_zeny_payments_append_the_v2_tail() {
        let mora = Payment::Unit {
            unit_id: "mora_coin".into(),
            pay_item_id: 6380,
        };
        assert_eq!(
            Action::List {
                inventory_index: 5,
                qty: 10,
                price: 3,
                payment: mora
            }
            .intent_line(),
            "list\t5\t10\t3\tmora_coin\t6380"
        );
        let barter = Payment::Unit {
            unit_id: "barter".into(),
            pay_item_id: 12103,
        };
        assert_eq!(
            Action::OrderCreate {
                item_id: 4001,
                qty: 1,
                price: 2,
                payment: barter
            }
            .intent_line(),
            "order_create\t4001\t1\t2\tbarter\t12103"
        );
        let blessings = Payment::Unit {
            unit_id: "blessings".into(),
            pay_item_id: 6635,
        };
        assert_eq!(
            Action::OrderCreate {
                item_id: 4001,
                qty: 1,
                price: 4,
                payment: blessings
            }
            .intent_line(),
            "order_create\t4001\t1\t4\tblessings\t6635"
        );
    }

    #[test]
    fn catalogue_and_unit_lines() {
        let units = builtin_units();
        assert!(units.iter().find(|unit| unit.id == "zeny").unwrap().enabled);
        assert!(
            units
                .iter()
                .filter(|unit| unit.id != "zeny")
                .all(|unit| !unit.enabled),
            "only zeny is enabled until the server says so"
        );
        for id in [
            "credits_earned",
            "credits_cosmetic",
            "blessings",
            "barter",
            "mora_coin",
            "gray_shard",
        ] {
            assert!(
                units.iter().any(|unit| unit.id == id),
                "{id} in the built-in catalogue"
            );
        }
        let unit = Unit::parse_line("UNIT\tnew_token\tepisode\tNew Token\t1000999\t3\t1").unwrap();
        assert_eq!(unit.label, "New Token");
        assert_eq!(unit.balance, Some(3));
        assert!(unit.enabled);
        assert_eq!(
            Unit::parse_line("UNIT\tbarter\tbarter\tBarter\t0\t-1\t1")
                .unwrap()
                .balance,
            None
        );
    }

    #[test]
    fn rows_name_their_unit_and_sort_grouped() {
        let units = builtin_units();
        let mut rows: Vec<Row> = [
            "ROW\tlisting\t1\t909\tJellopy\t10\t500\tA\t0",
            "ROW\tlisting\t2\t909\tJellopy\t10\t3\tB\t0\tmora_coin\t6380\tMora Coin",
            "ROW\tlisting\t3\t909\tJellopy\t10\t100\tC\t0\tzeny\t0\t",
            "ROW\tlisting\t4\t909\tJellopy\t10\t1\tD\t0\tmora_coin\t6380\tMora Coin",
        ]
        .iter()
        .map(|line| Row::parse_line(line).unwrap())
        .collect();
        assert_eq!(rows[0].unit_id, "zeny", "v1 rows are zeny");
        assert_eq!(rows[0].price_label(&units), "500z");
        assert_eq!(rows[1].price_label(&units), "3 x Mora Coin");
        sort_price_grouped(&mut rows, true);
        let ids: Vec<u64> = rows.iter().map(|row| row.id).collect();
        assert_eq!(ids, vec![3, 1, 4, 2], "grouped by unit, never converted");
    }
}
