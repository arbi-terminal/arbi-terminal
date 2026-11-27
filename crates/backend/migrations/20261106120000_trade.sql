CREATE TABLE trade (
    id BLOB PRIMARY KEY NOT NULL,
    cycle_id BLOB NOT NULL,
    group_id BLOB NOT NULL,
    description TEXT NOT NULL,
    timestamp TEXT NOT NULL
);
