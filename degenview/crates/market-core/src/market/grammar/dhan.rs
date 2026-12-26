//! Dhan ids are `<exchangeSegment>:<securityId>` (`NSE_EQ:1333` for Reliance, `IDX_I:13` for
//! NIFTY): the two halves its chart, quote and option-chain APIs take. The segment is folded to
//! capitals and the security id kept to its digits, so `nse_eq:1333` and `NSE_EQ:1333` are one
//! market. A name without the segment (`RELIANCE.NS`) is not an id here: the symbol picker finds
//! it in the scrip-master search and hands back the id.

use super::SymbolGrammar;

/// Splits an id into its exchange segment and security id (`NSE_EQ`, `1333`).
pub fn parse(id: &str) -> Option<(&str, &str)> {
    let (segment, security_id) = id.trim().split_once(':')?;
    let segment = segment.trim();
    let security_id = security_id.trim();
    if segment.is_empty()
        || security_id.is_empty()
        || !security_id.bytes().all(|b| b.is_ascii_digit())
    {
        return None;
    }
    Some((segment, security_id))
}

/// Whether `id` names an index (`IDX_I` on the National Exchange, `BSE_IDX` on the Bombay one).
pub fn is_index(id: &str) -> bool {
    matches!(parse(id).map(|(segment, _)| segment), Some("IDX_I" | "BSE_IDX"))
}

pub struct Grammar;

impl SymbolGrammar for Grammar {
    fn id(&self, symbol: &str) -> String {
        match parse(symbol) {
            Some((segment, security_id)) => {
                format!("{}:{}", segment.to_ascii_uppercase(), security_id)
            }
            None => symbol.trim().to_ascii_uppercase(),
        }
    }

    fn display(&self, symbol: &str) -> String {
        self.id(symbol)
    }

    fn base_asset(&self, symbol: &str) -> String {
        symbol.trim().to_owned()
    }

    /// A segment and a number say nothing to a reader: the picker shows the trading symbol and
    /// company the search gave the hit.
    fn is_opaque(&self, _id: &str) -> bool {
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ids_fold_the_segment_and_keep_the_security_id() {
        let grammar = Grammar;
        assert_eq!(grammar.id("nse_eq:1333"), "NSE_EQ:1333");
        assert_eq!(grammar.id(" IDX_I:13 "), "IDX_I:13");
        assert_eq!(grammar.id("RELIANCE.NS"), "RELIANCE.NS");
        assert!(is_index("IDX_I:13"));
        assert!(!is_index("NSE_EQ:1333"));
        assert_eq!(parse("NSE_FNO:49081"), Some(("NSE_FNO", "49081")));
        assert_eq!(parse("NSE_EQ:1333A"), None);
    }
}
