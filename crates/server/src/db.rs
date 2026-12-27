use rusqlite::{params, Connection, OptionalExtension};
use starwars_shared::{HeroProfile, PlacedBuild, PlanetId};
use std::sync::Mutex;

#[derive(Debug, Clone)]
pub struct AccountRow {
    pub id: String,
    pub username: String,
    pub password_hash: String,
}

pub struct GameDatabase {
    conn: Mutex<Connection>,
}

impl GameDatabase {
    pub fn open(path: &str) -> Result<Self, rusqlite::Error> {
        let conn = if path == ":memory:" {
            Connection::open_in_memory()?
        } else {
            if let Some(parent) = std::path::Path::new(path).parent() {
                if !parent.as_os_str().is_empty() {
                    let _ = std::fs::create_dir_all(parent);
                }
            }
            let c = Connection::open(path)?;
            let _ = c.pragma_update(None, "journal_mode", "WAL");
            c
        };
        let db = Self {
            conn: Mutex::new(conn),
        };
        db.init_schema()?;
        Ok(db)
    }

    fn init_schema(&self) -> Result<(), rusqlite::Error> {
        let conn = self.conn.lock().unwrap();
        conn.execute_batch(
            "
            CREATE TABLE IF NOT EXISTS accounts (
                id TEXT PRIMARY KEY,
                username TEXT NOT NULL UNIQUE COLLATE NOCASE,
                password_hash TEXT NOT NULL,
                created_at TEXT NOT NULL
            );
            CREATE TABLE IF NOT EXISTS sessions (
                token TEXT PRIMARY KEY,
                account_id TEXT NOT NULL,
                created_at TEXT NOT NULL,
                FOREIGN KEY (account_id) REFERENCES accounts(id) ON DELETE CASCADE
            );
            CREATE TABLE IF NOT EXISTS heroes (
                id TEXT PRIMARY KEY,
                account_id TEXT NOT NULL,
                data_json TEXT NOT NULL,
                updated_at TEXT NOT NULL,
                FOREIGN KEY (account_id) REFERENCES accounts(id) ON DELETE CASCADE
            );
            CREATE TABLE IF NOT EXISTS planet_builds (
                id TEXT PRIMARY KEY,
                planet_id TEXT NOT NULL,
                data_json TEXT NOT NULL,
                deleted INTEGER NOT NULL DEFAULT 0,
                updated_at TEXT NOT NULL
            );
            CREATE INDEX IF NOT EXISTS idx_heroes_account ON heroes(account_id);
            CREATE INDEX IF NOT EXISTS idx_builds_planet ON planet_builds(planet_id, deleted);
            ",
        )?;
        Ok(())
    }

    pub fn create_account(&self, id: &str, username: &str, password_hash: &str) -> Result<(), rusqlite::Error> {
        let conn = self.conn.lock().unwrap();
        conn.execute(
            "INSERT INTO accounts (id, username, password_hash, created_at) VALUES (?1, ?2, ?3, ?4)",
            params![id, username, password_hash, starwars_shared::now_iso()],
        )?;
        Ok(())
    }

    pub fn get_account_by_username(&self, username: &str) -> Option<AccountRow> {
        let conn = self.conn.lock().unwrap();
        conn.query_row(
            "SELECT id, username, password_hash FROM accounts WHERE username = ?1",
            params![username],
            |r| {
                Ok(AccountRow {
                    id: r.get(0)?,
                    username: r.get(1)?,
                    password_hash: r.get(2)?,
                })
            },
        )
        .optional()
        .ok()
        .flatten()
    }

    pub fn create_session(&self, token: &str, account_id: &str) -> Result<(), rusqlite::Error> {
        let conn = self.conn.lock().unwrap();
        conn.execute(
            "INSERT INTO sessions (token, account_id, created_at) VALUES (?1, ?2, ?3)",
            params![token, account_id, starwars_shared::now_iso()],
        )?;
        Ok(())
    }

    pub fn get_session_account(&self, token: &str) -> Option<AccountRow> {
        let conn = self.conn.lock().unwrap();
        conn.query_row(
            "SELECT a.id, a.username, a.password_hash
             FROM sessions s
             JOIN accounts a ON a.id = s.account_id
             WHERE s.token = ?1",
            params![token],
            |r| {
                Ok(AccountRow {
                    id: r.get(0)?,
                    username: r.get(1)?,
                    password_hash: r.get(2)?,
                })
            },
        )
        .optional()
        .ok()
        .flatten()
    }

    pub fn save_hero(&self, hero: &HeroProfile) -> Result<(), String> {
        let json = serde_json::to_string(hero).map_err(|e| e.to_string())?;
        let conn = self.conn.lock().unwrap();
        conn.execute(
            "INSERT INTO heroes (id, account_id, data_json, updated_at)
             VALUES (?1, ?2, ?3, ?4)
             ON CONFLICT(id) DO UPDATE SET data_json = excluded.data_json, updated_at = excluded.updated_at",
            params![hero.id, hero.account_id, json, hero.updated_at],
        )
        .map_err(|e| e.to_string())?;
        Ok(())
    }

    pub fn get_hero_by_id(&self, id: &str) -> Option<HeroProfile> {
        let conn = self.conn.lock().unwrap();
        let json: String = conn
            .query_row("SELECT data_json FROM heroes WHERE id = ?1", params![id], |r| r.get(0))
            .optional()
            .ok()??;
        serde_json::from_str(&json).ok()
    }

    pub fn list_heroes_by_account(&self, account_id: &str) -> Vec<HeroProfile> {
        let conn = self.conn.lock().unwrap();
        let Ok(mut stmt) = conn.prepare(
            "SELECT data_json FROM heroes WHERE account_id = ?1 ORDER BY updated_at DESC",
        ) else {
            return Vec::new();
        };
        let rows = stmt.query_map(params![account_id], |r| r.get::<_, String>(0));
        let Ok(rows) = rows else { return Vec::new() };
        rows.filter_map(|r| r.ok())
            .filter_map(|j| serde_json::from_str::<HeroProfile>(&j).ok())
            .collect()
    }

    pub fn delete_hero(&self, hero_id: &str, account_id: &str) -> bool {
        let conn = self.conn.lock().unwrap();
        conn.execute(
            "DELETE FROM heroes WHERE id = ?1 AND account_id = ?2",
            params![hero_id, account_id],
        )
        .map(|n| n > 0)
        .unwrap_or(false)
    }

    pub fn upsert_build(&self, build: &PlacedBuild) -> Result<(), String> {
        let json = serde_json::to_string(build).map_err(|e| e.to_string())?;
        let conn = self.conn.lock().unwrap();
        let existing_ts: Option<String> = conn
            .query_row(
                "SELECT updated_at FROM planet_builds WHERE id = ?1",
                params![build.id],
                |r| r.get(0),
            )
            .optional()
            .ok()
            .flatten();
        if let Some(ts) = existing_ts {
            if ts > build.updated_at {
                return Ok(());
            }
        }
        conn.execute(
            "INSERT INTO planet_builds (id, planet_id, data_json, deleted, updated_at)
             VALUES (?1, ?2, ?3, ?4, ?5)
             ON CONFLICT(id) DO UPDATE SET
               planet_id = excluded.planet_id,
               data_json = excluded.data_json,
               deleted = excluded.deleted,
               updated_at = excluded.updated_at",
            params![
                build.id,
                build.planet_id.as_str(),
                json,
                if build.deleted { 1 } else { 0 },
                build.updated_at
            ],
        )
        .map_err(|e| e.to_string())?;
        Ok(())
    }

    pub fn mark_build_deleted(&self, build_id: &str) -> Option<PlacedBuild> {
        let conn = self.conn.lock().unwrap();
        let json: String = conn
            .query_row(
                "SELECT data_json FROM planet_builds WHERE id = ?1",
                params![build_id],
                |r| r.get(0),
            )
            .optional()
            .ok()??;
        let mut build: PlacedBuild = serde_json::from_str(&json).ok()?;
        build.deleted = true;
        build.updated_at = starwars_shared::now_iso();
        let updated_json = serde_json::to_string(&build).ok()?;
        let _ = conn.execute(
            "UPDATE planet_builds SET data_json = ?1, deleted = 1, updated_at = ?2 WHERE id = ?3",
            params![updated_json, build.updated_at, build_id],
        );
        Some(build)
    }

    pub fn get_planet_builds(&self, planet_id: PlanetId) -> Vec<PlacedBuild> {
        let conn = self.conn.lock().unwrap();
        let Ok(mut stmt) = conn.prepare(
            "SELECT data_json FROM planet_builds WHERE planet_id = ?1 AND deleted = 0",
        ) else {
            return Vec::new();
        };
        let rows = stmt.query_map(params![planet_id.as_str()], |r| r.get::<_, String>(0));
        let Ok(rows) = rows else { return Vec::new() };
        rows.filter_map(|r| r.ok())
            .filter_map(|j| serde_json::from_str::<PlacedBuild>(&j).ok())
            .collect()
    }
}
