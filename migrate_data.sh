#!/bin/bash
set -euo pipefail

ORG="org"
TOKEN="my-super-secret-auth-token"
INFLUX_QUERY="query.flux"
CLICKHOUSE_DB="trades_db"
CLICKHOUSE_TABLE="trades"
CLICKHOUSE_HOST="http://localhost:8123"

influx query -f "$INFLUX_QUERY" --raw -o "$ORG" --token "$TOKEN" > trades.csv

sed -E -i '' '/^#(group|datatype|default)/d; s/^,result,table,//; s/^,,[0-9]+,//' trades.csv

clickhouse-client \
  --host=localhost \
  --query="INSERT INTO ${CLICKHOUSE_DB}.${CLICKHOUSE_TABLE} FORMAT CSVWithNames" \
  < trades.csv