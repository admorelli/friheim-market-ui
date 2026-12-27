//! Friheim Auction House plugin (client side).
//!
//! The Auction House replaces alt vending: one storefront per account,
//! fixed-price listings, buy orders with zeny escrow, offline sales,
//! claims and history. All rules live on the server
//! (`npc/custom/friheim/auction_house.txt` in friheim-server); this crate
//! only turns window actions into intent lines for the graphical window
//! protocol v1 (CZ 0x0F01 intent / ZC 0x0F02 BEGIN/ROW/END data). The
//! shipped client window (`src/ui/auction.rs` in friheim-client) mirrors
//! these actions; `/ah` and `/auction` open it. Nothing goes through chat.

/// Window actions, as intents. IDs and quantities are requests, never
/// facts: the server re-validates ownership, stock, zeny and limits.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Action {
    Open,
    Search(String),
    Sell,
    Orders,
    Mine,
    Claims,
    History,
    /// Buy `qty` units of a listing.
    Buy {
        listing_id: u64,
        qty: u64,
    },
    /// List `qty` units of an inventory entry at `price` zeny each.
    List {
        inventory_index: u64,
        qty: u64,
        price: u64,
    },
    /// Create a buy order (zeny escrowed by the server).
    OrderCreate {
        item_id: u32,
        qty: u64,
        price: u64,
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
    /// Claim one proceeds/return entry.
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
            } => format!("list\t{inventory_index}\t{qty}\t{price}"),
            Action::OrderCreate {
                item_id,
                qty,
                price,
            } => format!("order_create\t{item_id}\t{qty}\t{price}"),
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
        assert_eq!(
            Action::List {
                inventory_index: 5,
                qty: 10,
                price: 250
            }
            .intent_line(),
            "list\t5\t10\t250"
        );
        assert_eq!(
            Action::OrderCreate {
                item_id: 909,
                qty: 4,
                price: 300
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
}
