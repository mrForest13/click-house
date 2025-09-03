use clickhouse::Client;

pub struct MigrationTool {
    client: Client
}

impl MigrationTool {
    pub fn new(client: Client) -> Self {
        Self { client }
    }

    pub async fn run(&self) -> anyhow::Result<()> {
        self.client
            .query(
                "CREATE TABLE IF NOT EXISTS trades (
                time DateTime64(9, 'UTC'),
                order_id LowCardinality(String),
                trade_id LowCardinality(String),
                venue LowCardinality(String),
                chain_id LowCardinality(String),
                base_symbol LowCardinality(String),
                quote_symbol LowCardinality(String),
                side LowCardinality(String),
                market_type LowCardinality(String),
                account_name LowCardinality(String),
                price Float64,
                size Float64,
                trading_fees Float64,
                trading_fee_symbol LowCardinality(String),
                gas_fees Float64,
                gas_fee_symbol LowCardinality(String)
            )
            ENGINE = MergeTree()
            PARTITION BY toYYYYMM(time)
            ORDER BY (time, account_name, venue, market_type, side);",
            )
            .execute()
            .await?;

        Ok(())
    }
}