//! Delta India's ids are the contract symbols themselves (`C-BTC-85000-251226`) and `BTC` for
//! the underlying the chains sit on: the spellings its products, tickers and chart-history
//! endpoints take. The id is folded to capitals, so `c-btc-85000-251226` and the exchange's own
//! spelling are one market.

use super::SymbolGrammar;
use crate::market::delta;

pub struct Grammar;

impl SymbolGrammar for Grammar {
    fn id(&self, symbol: &str) -> String {
        symbol.trim().to_ascii_uppercase()
    }

    fn display(&self, symbol: &str) -> String {
        self.id(symbol)
    }

    /// A contract's asset is its underlying, never the `C` or `P` its name opens with.
    fn base_asset(&self, symbol: &str) -> String {
        let upper = symbol.trim().to_ascii_uppercase();
        if delta::is_contract(&upper) || upper == delta::UNDERLYING {
            return delta::UNDERLYING.to_owned();
        }
        upper
            .split(['/', '-', ' ', '_'])
            .next()
            .unwrap_or(&upper)
            .to_owned()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ids_fold_to_the_exchanges_spelling() {
        let grammar = Grammar;
        assert_eq!(grammar.id("c-btc-85000-251226"), "C-BTC-85000-251226");
        assert_eq!(grammar.id(" btc "), "BTC");
        assert_eq!(grammar.base_asset("C-BTC-85000-251226"), "BTC");
        assert_eq!(grammar.base_asset("BTC"), "BTC");
    }
}
