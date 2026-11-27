-- SQLx creates this table before running migrations. Keep its definition here
-- so the initial schema explicitly documents migration tracking.
CREATE TABLE IF NOT EXISTS _sqlx_migrations (
    version BIGINT PRIMARY KEY,
    description TEXT NOT NULL,
    installed_on TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP,
    success BOOLEAN NOT NULL,
    checksum BLOB NOT NULL,
    execution_time BIGINT NOT NULL
);

CREATE TABLE cycle (
	id BLOB PRIMARY KEY NOT NULL,
	created TEXT NOT NULL,
	status TEXT NOT NULL,
	description TEXT NOT NULL
);
CREATE INDEX cycle_status ON cycle (status);

CREATE TABLE subscription (
	id BLOB PRIMARY KEY NOT NULL,
	asset_id BLOB NOT NULL,
	cycle_id BLOB NOT NULL,
	UNIQUE (asset_id, cycle_id)
);
