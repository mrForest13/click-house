mod migration;
mod model;

use crate::migration::MigrationTool;
use crate::model::TradeRow;
use clickhouse::{Client, Row};
use serde::{Deserialize, Serialize};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let client = Client::default()
        .with_url("http://localhost:8123")
        .with_user("admin")
        .with_password("admin")
        .with_database("default");

    // Use https://github.com/pressly/goose in real example
    let migrations = MigrationTool::new(client.clone());

    migrations.run().await?;

    let mut cursor = client
        .query(
            "SELECT *
             FROM trades
            LIMIT 100
            "
        )
        .fetch::<TradeRow>()?;

    while let Some(row) = cursor.next().await? {
        println!("{:?}", row);
    }

    Ok(())
}
