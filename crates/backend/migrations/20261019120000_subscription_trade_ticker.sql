ALTER TABLE subscription RENAME TO subscription_old;

CREATE TABLE subscription (
    id BLOB PRIMARY KEY NOT NULL,
    trade_ticker TEXT NOT NULL,
    cycle_id BLOB NOT NULL,
    UNIQUE (trade_ticker, cycle_id)
);

DROP TABLE subscription_old;
