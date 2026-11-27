const TRADE_API_ENTRY_POINT: &str = "https://api.finam.ru:443";
const SI_SERVICE_ENTRY_POINT: &str = "https://si.finam.ru";

#[derive(Debug)]
pub struct TradeAPI {
    pub entry_point: String,
}

#[derive(Debug)]
pub struct SIService {
    pub refresh_access_token_url: String,
    pub get_public_collections_url: String,
    pub get_collections_url: String,
    pub get_spread_collections_url: String,
    pub get_public_spreads_url: String,
    pub get_spreads_url: String,
    pub get_spread_url: String,
    pub get_formula_history_url: String,
    pub subscribe_spreads_url: String,
    pub spreads_stream_url: String,
}

#[derive(Debug)]
pub struct Config {
    pub trade_api: TradeAPI,
    pub si: SIService,
}

impl Config {
    pub fn new() -> Self {
        let trade_api = TradeAPI {
            entry_point: TRADE_API_ENTRY_POINT.to_owned(),
        };

        let si = SIService {
            refresh_access_token_url: format!(
                "{}/api/refresh-access-token",
                SI_SERVICE_ENTRY_POINT
            ),
            get_collections_url: format!(
                "{}/api/si/spread-builder/get-collections",
                SI_SERVICE_ENTRY_POINT
            ),
            get_spread_collections_url: format!(
                "{}/api/si/spread-builder/get-spread-collections",
                SI_SERVICE_ENTRY_POINT
            ),
            get_spreads_url: format!(
                "{}/api/si/spread-builder/get-spreads",
                SI_SERVICE_ENTRY_POINT
            ),
            get_public_collections_url: format!(
                "{}/api/si/spread-builder/get-public-collections",
                SI_SERVICE_ENTRY_POINT
            ),
            get_public_spreads_url: format!(
                "{}/api/si/spread-builder/get-public-spreads",
                SI_SERVICE_ENTRY_POINT
            ),
            get_spread_url: format!(
                "{}/api/si/spread-builder/get-spread",
                SI_SERVICE_ENTRY_POINT
            ),
            get_formula_history_url: format!(
                "{}/api/si/md/get-formula-history",
                SI_SERVICE_ENTRY_POINT
            ),
            subscribe_spreads_url: format!("{}/api/si/subscribe-spreads", SI_SERVICE_ENTRY_POINT),
            spreads_stream_url: format!("{}/broadcast/si/spreads-stream", SI_SERVICE_ENTRY_POINT),
        };

        Self { trade_api, si }
    }
}
