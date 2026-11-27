CREATE TABLE account_order (
    account_id TEXT NOT NULL,
    order_id TEXT NOT NULL,
    trade_ticker TEXT NOT NULL,
    created TEXT NOT NULL,
    PRIMARY KEY (account_id, order_id)
);
