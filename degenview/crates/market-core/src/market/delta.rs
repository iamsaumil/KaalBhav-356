//! Delta India's BTC option contracts, named as the exchange names them: `C-BTC-85000-251226` is
//! a call on BTC, strike 85000, expiring 2026-12-25 (the tail is `DDMMYY`). The products and
//! tickers endpoints key those contracts by the same symbol, and the chart history takes it
//! back unchanged, so everything the app needs to know about one comes from the symbol alone.
//! Market data there is public: no login is asked for or held.

use crate::calendar::{civil_from_days, days_from_civil};

/// The underlying the option chains are listed on.
pub const UNDERLYING: &str = "BTC";

/// Delta's perpetual on the underlying, the symbol its chart history takes for the underlying
/// itself.
pub const PERPETUAL: &str = "BTCUSD";

/// One BTC option contract, read out of its symbol.
#[derive(Clone, Debug, PartialEq)]
pub struct DeltaContract {
    pub is_call: bool,
    pub strike: f64,
    /// The expiry date, as days since 1970-01-01.
    pub expiry_day: i64,
}

/// The contract `symbol` names, in any case; `None` for anything else.
pub fn parse_contract(symbol: &str) -> Option<DeltaContract> {
    let symbol = symbol.trim();
    let (right, rest) = symbol.split_once('-')?;
    let is_call = match right.to_ascii_uppercase().as_str() {
        "C" => true,
        "P" => false,
        _ => return None,
    };
    let (asset, rest) = rest.split_once('-')?;
    if !asset.eq_ignore_ascii_case(UNDERLYING) {
        return None;
    }
    let (strike_text, code) = rest.rsplit_once('-')?;
    let strike: f64 = strike_text.parse().ok()?;
    if !strike.is_finite() || strike <= 0.0 || code.len() != 6 || !code.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    let day: i64 = code[..2].parse().ok()?;
    let month: i64 = code[2..4].parse().ok()?;
    let year: i64 = 2_000 + code[4..].parse::<i64>().ok()?;
    let expiry_day = days_from_civil(year, month, day);
    // A date that does not exist (a 31 February) comes back as another one.
    if civil_from_days(expiry_day) != (year, month, day) {
        return None;
    }
    Some(DeltaContract {
        is_call,
        strike,
        expiry_day,
    })
}

/// Whether `symbol` names one of the BTC option contracts.
pub fn is_contract(symbol: &str) -> bool {
    parse_contract(symbol).is_some()
}

/// The expiry date of `expiry_day` as the tickers endpoint takes it (`25-12-2026`).
pub fn expiry_param(expiry_day: i64) -> String {
    let (year, month, day) = civil_from_days(expiry_day);
    format!("{day:02}-{month:02}-{year:04}")
}

/// The expiry date of `expiry_day` as a contract symbol's tail writes it (`251226`).
pub fn expiry_code(expiry_day: i64) -> String {
    let (year, month, day) = civil_from_days(expiry_day);
    format!("{day:02}{month:02}{:02}", year.rem_euclid(100))
}

/// The symbol Delta's chart history takes for the market `id` names: a contract's own symbol,
/// the perpetual's for the underlying itself. `None` for anything else.
pub fn history_symbol(id: &str) -> Option<String> {
    let id = id.trim().to_ascii_uppercase();
    if is_contract(&id) {
        Some(id)
    } else if id == UNDERLYING || id == PERPETUAL {
        Some(PERPETUAL.to_owned())
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_contract_is_read_out_of_its_symbol() {
        let call = parse_contract("C-BTC-85000-251226").expect("a call");
        assert!(call.is_call);
        assert_eq!(call.strike, 85_000.0);
        assert_eq!(civil_from_days(call.expiry_day), (2026, 12, 25));
        let put = parse_contract("p-btc-85000.5-260102").expect("a put");
        assert!(!put.is_call);
        assert_eq!(put.strike, 85_000.5);
        assert_eq!(civil_from_days(put.expiry_day), (2026, 1, 2));
        assert_eq!(expiry_param(call.expiry_day), "25-12-2026");
        assert_eq!(expiry_code(call.expiry_day), "251226");
    }

    #[test]
    fn nothing_else_is_a_contract() {
        for symbol in [
            "",
            "BTC",
            "BTCUSD",
            "C-BTC-85000",
            "X-BTC-85000-251226",
            "C-ETH-3000-251226",
            "C-BTC-0-251226",
            "C-BTC--85000-251226",
            "C-BTC-85000-311326",
            "C-BTC-85000-25132",
            "C-BTC-85000-2512267",
            "AAPL261218C00200000",
        ] {
            assert_eq!(parse_contract(symbol), None, "{symbol}");
        }
    }

    #[test]
    fn the_history_symbol_is_the_contracts_own_or_the_perpetuals() {
        assert_eq!(history_symbol("C-BTC-85000-251226").as_deref(), Some("C-BTC-85000-251226"));
        assert_eq!(history_symbol("btc").as_deref(), Some("BTCUSD"));
        assert_eq!(history_symbol("BTCUSD").as_deref(), Some("BTCUSD"));
        assert_eq!(history_symbol("ETH"), None);
    }
}
