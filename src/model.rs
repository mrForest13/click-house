use clickhouse::Row;
use serde::{Deserialize, Serialize};

#[derive(Debug, Row, Serialize, Deserialize)]
pub struct TradeRow {
    pub time: i64,
    pub order_id: String,
    pub trade_id: String,
    pub venue: String,
    pub chain_id: String,
    pub base_symbol: String,
    pub quote_symbol: String,
    pub side: String,
    pub market_type: String,
    pub account_name: String,
    pub price: f64,
    pub size: f64,
    pub trading_fees: f64,
    pub trading_fee_symbol: String,
    pub gas_fees: f64,
    pub gas_fee_symbol: String,
}