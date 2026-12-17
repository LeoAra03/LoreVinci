-- Caché local de recursos generados. Nunca contiene URL remotas ni se sincroniza.
CREATE TABLE asset_cache(
  cache_key TEXT PRIMARY KEY,
  mime      TEXT NOT NULL CHECK (mime IN ('image/svg+xml','image/png','image/jpeg','image/webp')),
  payload   BLOB NOT NULL,
  created_at TEXT NOT NULL DEFAULT (datetime('now'))
);
CREATE INDEX ix_asset_cache_created ON asset_cache(created_at);
INSERT INTO meta_schema(version) VALUES (2);
