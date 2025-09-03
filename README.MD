## Rust library support and maturity
1. https://github.com/ClickHouse/clickhouse-rs - official pure Rust typed client for ClickHouse DB. It is actively maintained (last commit was created a week ago).
2. https://github.com/suharev7/clickhouse-rs/tree/master - second most popular client based on github stars. It seems that it hasn't been actively developed for a long time. Last commit on main branch was created 4 years ago.

## Grafana plug in support -> https://grafana.com/grafana/plugins/grafana-clickhouse-datasource/
It doesn't require Pro version. ClickHouse source can be use as source for grafana alerting.
I managed to create simple dashboard with showing volume per exchange, side and market

```sql
SELECT
venue,
base_symbol,
quote_symbol,
COUNT(price) AS count,
SUM(price * size) AS total_volume_value
FROM trades
WHERE $__timeFilter(time)
GROUP BY
venue,
base_symbol,
quote_symbol
ORDER BY total_volume_value DESC;
```

## How would we store market data, orders and metrics
ClickHouse tables could be created based on Influx measurement e.g

```rust
#[derive(Clone, Debug, InfluxDbWriteable, Deserialize)]
pub struct InfluxTradeData {
    pub time: DateTime<Utc>,
    pub order_id: String,
    pub trade_id: String,
    #[influxdb(tag)]
    pub venue: String,
    #[influxdb(tag)]
    pub chain_id: String,
    #[influxdb(tag)]
    pub base_symbol: String,
    #[influxdb(tag)]
    pub quote_symbol: String,
    #[influxdb(tag)]
    pub side: String,
    #[influxdb(tag)]
    pub market_type: String,
    #[influxdb(tag)]
    pub account_name: String,
    pub price: f64,
    pub size: f64,
    pub trading_fees: f64,
    pub trading_fee_symbol: String,
    pub gas_fees: f64,
    pub gas_fee_symbol: String,
}
```
can be replaced by

```rust
#[derive(Debug, Row, Serialize, Deserialize)]
pub struct Trade {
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
```

We need to be careful to choose the appropriate ordering so that our queries and searches remain optimal.

```sql 
ORDER BY (time, account_name, venue, market_type, side) 
```

If needed, we can create a view with a different ordering to optimize queries for other access patterns.

```sql 
CREATE VIEW trades_by_order_id AS
SELECT *
FROM trades
ORDER BY order_id, time 
```

## Schema migration, how would this be handled. Would it result in a recompute of previous data?
ClickHouse cannot create tables automatically on the first insert as InfluxDB does. LS core needs to use a migration script or call CREATE TABLE from the code (Example can be find in main class).

In the repository, the migrate_data.sh script can be found, which allows data from the trades measurement to be extracted and a CSV file to be prepared, which can then be imported into ClickHouse. It should be noted, however, that while migration is possible, this may not be the best solution for handling large amounts of data.

## Summarize

It seems that the Influx client can be easily replaced by the ClickHouse client. The same applies to schemas and structures in the code — only minor modifications are needed. However, at this moment, we are not entirely able to answer the question of what ClickHouse does better than TimescaleDB, which requires further research.