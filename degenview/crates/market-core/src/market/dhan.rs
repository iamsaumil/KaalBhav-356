//! Dhan's login and its segment names: what the scrip master writes (`SEM_EXM_EXCH_ID` +
//! `SEM_SEGMENT` letter + `SEM_INSTRUMENT_NAME`) against what its chart, quote and option-chain
//! APIs take as `exchangeSegment` and `instrument` (measured against Dhan's published instrument
//! list annexure, 2026-12-26).

/// The Dhan login the user pasted in Settings: client id and access token, sent as the
/// `client-id` and `access-token` headers. Kept out of logs by a redacted `Debug`.
#[derive(Clone, Default, PartialEq, Eq)]
pub struct DhanCredentials {
    pub client_id: String,
    pub access_token: String,
}

impl DhanCredentials {
    /// Both fields as typed, trimmed the way they will be sent.
    pub fn trimmed(&self) -> Self {
        Self {
            client_id: self.client_id.trim().to_owned(),
            access_token: self.access_token.trim().to_owned(),
        }
    }

    /// Whether both halves of the login are there.
    pub fn is_configured(&self) -> bool {
        !self.client_id.trim().is_empty() && !self.access_token.trim().is_empty()
    }
}

impl std::fmt::Debug for DhanCredentials {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("DhanCredentials")
            .field("client_id", &self.client_id)
            .field("access_token", &"<redacted>")
            .finish()
    }
}

/// The `exchangeSegment` Dhan's APIs take for one scrip-master row: the exchange id and segment
/// letter the master writes, with the instrument name where the letter alone does not settle it
/// (MCX futures against its options). `None` for a row of an exchange or segment Dhan's data
/// APIs do not serve here.
pub fn api_segment(exchange: &str, segment: &str, instrument: &str) -> Option<&'static str> {
    match (exchange.trim().to_ascii_uppercase().as_str(), segment.trim()) {
        ("NSE", "E") => Some("NSE_EQ"),
        ("NSE", "D") => Some("NSE_FNO"),
        ("NSE", "C") => Some("NSE_CURR"),
        ("NSE", "I") => Some("IDX_I"),
        ("BSE", "E") => Some("BSE_EQ"),
        ("BSE", "D") => Some("BSE_FNO"),
        ("BSE", "C") => Some("BSE_CURR"),
        ("BSE", "I") => Some("BSE_IDX"),
        ("MCX", _) if instrument.trim().eq_ignore_ascii_case("OPTFUT") => Some("MCX_OPT"),
        ("MCX", _) => Some("MCX_FUT"),
        _ => None,
    }
}

/// The segment an option contract's own id carries, for a chain read on `underlying_segment`:
/// the contracts trade the derivatives segment of the underlying's exchange (index options on
/// NSE_FNO, MCX options on MCX_OPT).
pub fn contract_segment(underlying_segment: &str) -> &'static str {
    match underlying_segment {
        "BSE_EQ" | "BSE_FNO" | "BSE_CURR" | "BSE_IDX" => "BSE_FNO",
        "MCX_FUT" | "MCX_OPT" => "MCX_OPT",
        _ => "NSE_FNO",
    }
}

/// Whether an API `exchangeSegment` carries open interest per candle (the derivatives segments).
pub fn carries_open_interest(segment: &str) -> bool {
    matches!(segment, "NSE_FNO" | "BSE_FNO" | "MCX_FUT" | "MCX_OPT")
}
