//! Friheim Auction House plugin (client side).
//!
//! The Auction House replaces alt vending: one storefront per account,
//! fixed-price listings, buy orders with zeny escrow, offline sales,
//! claims and history. All rules live on the server
//! (`npc/custom/friheim/auction_house.txt` in friheim-server); this crate
//! only turns window actions into intents the client host sends as
//! `@ah ...`. In the shipped client, `/ah` and `/auction` do the same.

/// Window actions, as intents.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Action {
    Open,
    Search(String),
    List,
    Orders,
    Mine,
    Claims,
    History,
}

impl Action {
    /// The `@ah` line for this action. Search terms are trimmed and
    /// capped; the server re-validates everything regardless.
    pub fn intent_line(&self) -> String {
        match self {
            Action::Open => "@ah".to_owned(),
            Action::Search(term) => {
                let term: String = term.trim().chars().take(48).collect();
                if term.is_empty() {
                    "@ah".to_owned()
                } else {
                    format!("@ah search {term}")
                }
            }
            Action::List => "@ah list".to_owned(),
            Action::Orders => "@ah orders".to_owned(),
            Action::Mine => "@ah mine".to_owned(),
            Action::Claims => "@ah claims".to_owned(),
            Action::History => "@ah history".to_owned(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn actions_map_to_ah_intents() {
        assert_eq!(Action::Open.intent_line(), "@ah");
        assert_eq!(Action::Search(" Poring Card ".into()).intent_line(), "@ah search Poring Card");
        assert_eq!(Action::Search("  ".into()).intent_line(), "@ah");
        assert_eq!(Action::Claims.intent_line(), "@ah claims");
    }
}
