-- LoreVinci — migración 0001 (Anexo A del encargo).
--
-- Los tres PRAGMA del Anexo A (journal_mode=WAL, synchronous=NORMAL,
-- foreign_keys=ON) los aplica la capa de conexión en cada apertura, antes de
-- las migraciones: un PRAGMA journal_mode no puede ejecutarse dentro de la
-- transacción que aplica el archivo. El resto del contenido es idéntico al
-- Anexo A. Convención: cada archivo inserta su fila en meta_schema.

CREATE TABLE meta_schema(
  version    INTEGER PRIMARY KEY,
  applied_at TEXT NOT NULL DEFAULT (datetime('now'))
);
INSERT INTO meta_schema(version) VALUES (1);

CREATE TABLE setting(
  key   TEXT PRIMARY KEY,
  value TEXT NOT NULL,
  scope TEXT NOT NULL DEFAULT 'app'
      CHECK (scope IN ('app','project','theme'))
);

CREATE TABLE project(
  id             TEXT PRIMARY KEY,
  title          TEXT NOT NULL,
  slug           TEXT NOT NULL UNIQUE,
  kind           TEXT NOT NULL CHECK (kind IN ('fic','rol')),
  genre          TEXT,
  audience       TEXT,
  tone           TEXT,
  pov            TEXT NOT NULL DEFAULT 'tercera-limitada',
  tense          TEXT NOT NULL DEFAULT 'pasado',
  target_pages   INTEGER NOT NULL DEFAULT 90 CHECK (target_pages BETWEEN 1 AND 400),
  words_per_page INTEGER NOT NULL DEFAULT 250 CHECK (words_per_page BETWEEN 100 AND 400),
  status         TEXT NOT NULL DEFAULT 'draft'
                 CHECK (status IN ('draft','writing','revision','closed')),
  seed           TEXT NOT NULL,
  canon_sealed   INTEGER NOT NULL DEFAULT 0,
  created_at     TEXT NOT NULL DEFAULT (datetime('now')),
  updated_at     TEXT NOT NULL DEFAULT (datetime('now')),
  deleted_at     TEXT
);
CREATE INDEX ix_project_status ON project(status, updated_at DESC);

CREATE TABLE chapter(
  id          TEXT PRIMARY KEY,
  project_id  TEXT NOT NULL REFERENCES project(id) ON DELETE CASCADE,
  idx         INTEGER NOT NULL,
  title       TEXT NOT NULL DEFAULT '',
  goal        TEXT,
  beat        TEXT,
  status      TEXT NOT NULL DEFAULT 'hueco'
              CHECK (status IN ('hueco','borrador','revisado','cerrado')),
  word_count  INTEGER NOT NULL DEFAULT 0,
  updated_at  TEXT NOT NULL DEFAULT (datetime('now')),
  UNIQUE (project_id, idx)
);

CREATE TABLE paragraph(
  id          TEXT PRIMARY KEY,
  chapter_id  TEXT NOT NULL REFERENCES chapter(id) ON DELETE CASCADE,
  idx         INTEGER NOT NULL,
  kind        TEXT NOT NULL DEFAULT 'prosa'
              CHECK (kind IN ('prosa','dialogo','escena','nota')),
  speaker_id  TEXT REFERENCES character(id) ON DELETE SET NULL,
  body        TEXT NOT NULL,
  words       INTEGER NOT NULL DEFAULT 0,
  locked      INTEGER NOT NULL DEFAULT 0,
  updated_at  TEXT NOT NULL DEFAULT (datetime('now'))
);
CREATE INDEX ix_paragraph_chapter ON paragraph(chapter_id, idx);

CREATE VIRTUAL TABLE paragraph_fts USING fts5(
  body, content='paragraph', content_rowid='rowid',
  tokenize='unicode61 remove_diacritics 2'
);
CREATE TRIGGER trg_paragraph_ai AFTER INSERT ON paragraph BEGIN
  INSERT INTO paragraph_fts(rowid, body) VALUES (new.rowid, new.body);
END;
CREATE TRIGGER trg_paragraph_ad AFTER DELETE ON paragraph BEGIN
  INSERT INTO paragraph_fts(paragraph_fts, rowid, body)
  VALUES ('delete', old.rowid, old.body);
END;
CREATE TRIGGER trg_paragraph_au AFTER UPDATE ON paragraph BEGIN
  INSERT INTO paragraph_fts(paragraph_fts, rowid, body)
  VALUES ('delete', old.rowid, old.body);
  INSERT INTO paragraph_fts(rowid, body) VALUES (new.rowid, new.body);
END;

CREATE TABLE character(
  id          TEXT PRIMARY KEY,
  project_id  TEXT NOT NULL REFERENCES project(id) ON DELETE CASCADE,
  name        TEXT NOT NULL,
  role        TEXT NOT NULL DEFAULT 'secundario'
              CHECK (role IN ('protagonista','antagonista','aliado','secundario','menor')),
  archetype   TEXT,
  tier        TEXT NOT NULL DEFAULT 'E' CHECK (tier IN ('E','D','C','B','A','S')),
  register    TEXT,
  tic         TEXT,
  desire      TEXT,
  fear        TEXT,
  secret      TEXT,
  age         INTEGER,
  pronouns    TEXT,
  alive       INTEGER NOT NULL DEFAULT 1,
  affinity_trust     INTEGER NOT NULL DEFAULT 0,
  affinity_attract   INTEGER NOT NULL DEFAULT 0,
  affinity_respect   INTEGER NOT NULL DEFAULT 0,
  loyalty     INTEGER NOT NULL DEFAULT 50,
  court_stage INTEGER NOT NULL DEFAULT 0 CHECK (court_stage BETWEEN 0 AND 5),
  notes       TEXT
);
CREATE INDEX ix_character_project ON character(project_id, role);

CREATE TABLE place(
  id         TEXT PRIMARY KEY,
  project_id TEXT NOT NULL REFERENCES project(id) ON DELETE CASCADE,
  name       TEXT NOT NULL,
  kind       TEXT NOT NULL DEFAULT 'otro',
  parent_id  TEXT REFERENCES place(id) ON DELETE SET NULL,
  hazard     TEXT,
  notes      TEXT
);

CREATE TABLE item(
  id          TEXT PRIMARY KEY,
  project_id  TEXT NOT NULL REFERENCES project(id) ON DELETE CASCADE,
  name        TEXT NOT NULL,
  holder_id   TEXT REFERENCES character(id) ON DELETE SET NULL,
  condition   INTEGER NOT NULL DEFAULT 100 CHECK (condition BETWEEN 0 AND 100),
  lost        INTEGER NOT NULL DEFAULT 0,
  notes       TEXT
);

CREATE TABLE rule(
  id         TEXT PRIMARY KEY,
  project_id TEXT NOT NULL REFERENCES project(id) ON DELETE CASCADE,
  scope      TEXT NOT NULL CHECK (scope IN ('fisica','social','magia','tecnica')),
  body       TEXT NOT NULL,
  hard       INTEGER NOT NULL DEFAULT 1
);

CREATE TABLE faction(
  id          TEXT PRIMARY KEY,
  project_id  TEXT NOT NULL REFERENCES project(id) ON DELETE CASCADE,
  name        TEXT NOT NULL,
  goal        TEXT,
  method      TEXT,
  resource    TEXT,
  rift        TEXT,
  power       INTEGER NOT NULL DEFAULT 50 CHECK (power BETWEEN 0 AND 100)
);

CREATE TABLE reputation(
  faction_id  TEXT NOT NULL REFERENCES faction(id) ON DELETE CASCADE,
  character_id TEXT NOT NULL REFERENCES character(id) ON DELETE CASCADE,
  value       INTEGER NOT NULL DEFAULT 0 CHECK (value BETWEEN -100 AND 100),
  PRIMARY KEY (faction_id, character_id)
);

CREATE TABLE relation(
  a_id     TEXT NOT NULL REFERENCES character(id) ON DELETE CASCADE,
  b_id     TEXT NOT NULL REFERENCES character(id) ON DELETE CASCADE,
  kind     TEXT NOT NULL,
  strength INTEGER NOT NULL DEFAULT 0,
  PRIMARY KEY (a_id, b_id, kind)
);

CREATE TABLE event(
  id         TEXT PRIMARY KEY,
  project_id TEXT NOT NULL REFERENCES project(id) ON DELETE CASCADE,
  turn_id    TEXT,
  kind       TEXT NOT NULL,
  body       TEXT NOT NULL,
  weight     INTEGER NOT NULL DEFAULT 1,
  created_at TEXT NOT NULL DEFAULT (datetime('now'))
);

CREATE TABLE timeline_node(
  id         TEXT PRIMARY KEY,
  project_id TEXT NOT NULL REFERENCES project(id) ON DELETE CASCADE,
  year       INTEGER NOT NULL,
  body       TEXT NOT NULL,
  active     INTEGER NOT NULL DEFAULT 0
);

CREATE TABLE fact(
  id         TEXT PRIMARY KEY,
  project_id TEXT NOT NULL REFERENCES project(id) ON DELETE CASCADE,
  subject    TEXT NOT NULL,
  predicate  TEXT NOT NULL,
  object     TEXT NOT NULL,
  turn_id    TEXT,
  source     TEXT NOT NULL CHECK (source IN ('motor','autor','importado')),
  created_at TEXT NOT NULL DEFAULT (datetime('now'))
);
CREATE INDEX ix_fact_subject ON fact(project_id, subject);

CREATE TABLE contradiction(
  id         TEXT PRIMARY KEY,
  project_id TEXT NOT NULL REFERENCES project(id) ON DELETE CASCADE,
  fact_a     TEXT NOT NULL REFERENCES fact(id) ON DELETE CASCADE,
  fact_b     TEXT NOT NULL REFERENCES fact(id) ON DELETE CASCADE,
  kind       TEXT NOT NULL,
  severity   INTEGER NOT NULL DEFAULT 1 CHECK (severity BETWEEN 1 AND 3),
  resolved   INTEGER NOT NULL DEFAULT 0
);

CREATE TABLE clock(
  id         TEXT PRIMARY KEY,
  project_id TEXT NOT NULL REFERENCES project(id) ON DELETE CASCADE,
  name       TEXT NOT NULL,
  segments   INTEGER NOT NULL DEFAULT 4 CHECK (segments BETWEEN 2 AND 12),
  filled     INTEGER NOT NULL DEFAULT 0,
  visible    INTEGER NOT NULL DEFAULT 1,
  consequence TEXT
);

CREATE TABLE skill(
  id         TEXT PRIMARY KEY,
  character_id TEXT NOT NULL REFERENCES character(id) ON DELETE CASCADE,
  name       TEXT NOT NULL,
  domain     TEXT,
  level      INTEGER NOT NULL DEFAULT 1,
  uses       INTEGER NOT NULL DEFAULT 0,
  last_used_turn INTEGER NOT NULL DEFAULT 0,
  passive    INTEGER NOT NULL DEFAULT 0,
  UNIQUE (character_id, name)
);

CREATE TABLE title(
  id           TEXT PRIMARY KEY,
  character_id TEXT NOT NULL REFERENCES character(id) ON DELETE CASCADE,
  name         TEXT NOT NULL,
  source       TEXT NOT NULL,
  public       INTEGER NOT NULL DEFAULT 1,
  earned_turn  INTEGER NOT NULL
);

CREATE TABLE wound(
  id           TEXT PRIMARY KEY,
  character_id TEXT NOT NULL REFERENCES character(id) ON DELETE CASCADE,
  part         TEXT NOT NULL
               CHECK (part IN ('cabeza','torso','brazo_izq','brazo_der','pierna_izq','pierna_der')),
  severity     INTEGER NOT NULL CHECK (severity BETWEEN 1 AND 3),
  effect       TEXT NOT NULL,
  turn_id      TEXT,
  healed       INTEGER NOT NULL DEFAULT 0
);

CREATE TABLE property(
  id         TEXT PRIMARY KEY,
  project_id TEXT NOT NULL REFERENCES project(id) ON DELETE CASCADE,
  place_id   TEXT REFERENCES place(id) ON DELETE SET NULL,
  name       TEXT NOT NULL,
  kind       TEXT NOT NULL CHECK (kind IN ('casa','taberna','herreria','terreno','nave')),
  value      INTEGER NOT NULL DEFAULT 0,
  upkeep     INTEGER NOT NULL DEFAULT 0,
  tax_due    INTEGER NOT NULL DEFAULT 0,
  due_turn   INTEGER
);

CREATE TABLE business(
  id          TEXT PRIMARY KEY,
  property_id TEXT NOT NULL REFERENCES property(id) ON DELETE CASCADE,
  income      INTEGER NOT NULL DEFAULT 0,
  staff       INTEGER NOT NULL DEFAULT 0,
  incidents   INTEGER NOT NULL DEFAULT 0
);

CREATE TABLE contract(
  id         TEXT PRIMARY KEY,
  project_id TEXT NOT NULL REFERENCES project(id) ON DELETE CASCADE,
  title      TEXT NOT NULL,
  rank       TEXT NOT NULL CHECK (rank IN ('E','D','C','B','A','S')),
  reward     INTEGER NOT NULL,
  deadline   INTEGER NOT NULL,
  posted_turn INTEGER NOT NULL,
  taken_by   TEXT,
  status     TEXT NOT NULL DEFAULT 'abierto'
             CHECK (status IN ('abierto','tomado','expirado','cumplido','fallido'))
);

CREATE TABLE god(
  id          TEXT PRIMARY KEY,
  project_id  TEXT NOT NULL REFERENCES project(id) ON DELETE CASCADE,
  name        TEXT NOT NULL,
  domain      TEXT NOT NULL,
  attention   INTEGER NOT NULL DEFAULT 0 CHECK (attention BETWEEN 0 AND 100),
  stance      TEXT NOT NULL DEFAULT 'neutral'
              CHECK (stance IN ('favor','neutral','castigo'))
);

CREATE TABLE secret(
  id          TEXT PRIMARY KEY,
  project_id  TEXT NOT NULL REFERENCES project(id) ON DELETE CASCADE,
  body        TEXT NOT NULL,
  fragments_total INTEGER NOT NULL DEFAULT 3,
  fragments_found INTEGER NOT NULL DEFAULT 0,
  revealed    INTEGER NOT NULL DEFAULT 0
);

CREATE TABLE turn(
  id          TEXT PRIMARY KEY,
  project_id  TEXT NOT NULL REFERENCES project(id) ON DELETE CASCADE,
  idx         INTEGER NOT NULL,
  intent      TEXT NOT NULL,
  input       TEXT NOT NULL,
  dc          INTEGER,
  roll        INTEGER,
  margin      INTEGER,
  band        TEXT,
  created_at  TEXT NOT NULL DEFAULT (datetime('now')),
  UNIQUE (project_id, idx)
);

CREATE TABLE snapshot(
  id         TEXT PRIMARY KEY,
  project_id TEXT NOT NULL REFERENCES project(id) ON DELETE CASCADE,
  path       TEXT NOT NULL,
  sha256     TEXT NOT NULL,
  reason     TEXT NOT NULL,
  created_at TEXT NOT NULL DEFAULT (datetime('now'))
);

CREATE TABLE research_cache(
  topic      TEXT PRIMARY KEY,
  payload    TEXT NOT NULL,
  source     TEXT NOT NULL,
  fetched_at TEXT NOT NULL,
  expires_at TEXT NOT NULL
);

CREATE TABLE theme(
  id         TEXT PRIMARY KEY,
  name       TEXT NOT NULL,
  tokens     TEXT NOT NULL,
  builtin    INTEGER NOT NULL DEFAULT 0
);

CREATE TABLE session_log(
  id         TEXT PRIMARY KEY,
  project_id TEXT,
  kind       TEXT NOT NULL,
  payload    TEXT,
  created_at TEXT NOT NULL DEFAULT (datetime('now'))
);
