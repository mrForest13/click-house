from(bucket:"main")
|> range(start: -30d)
|> filter(fn: (r) => r._measurement == "trades")
|> pivot(
    rowKey:["_time"],
    columnKey: ["_field"],
    valueColumn: "_value"
)
|> map(fn: (r) => ({
    time: uint(v: r._time),
    order_id: r.order_id,
    trade_id: r.trade_id,
    venue: r.venue,
    chain_id: r.chain_id,
    base_symbol: r.base_symbol,
    quote_symbol: r.quote_symbol,
    side: r.side,
    market_type: r.market_type,
    account_name: r.account_name,
    price: r.price,
    size: r.size,
    trading_fees: r.trading_fees,
    trading_fee_symbol: r.trading_fee_symbol,
    gas_fees: r.gas_fees,
    gas_fee_symbol: r.gas_fee_symbol
}))