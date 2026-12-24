use dioxus::prelude::*;
use serde::{Deserialize, Serialize};

use crate::state::WebNote;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SqlitePayload {
    pub notes: Vec<WebNote>,
}

/// Initialize browser SQLite (sql.js WASM + IndexedDB persistence) and return
/// any persisted notes along with whether SQLite WASM initialized cleanly.
pub async fn init_web_sqlite(starter: &[WebNote]) -> (bool, Vec<WebNote>) {
    let starter_json = serde_json::to_string(starter).unwrap_or_else(|_| "[]".to_string());
    let mut eval = document::eval(
        r#"
        const starterJson = await dioxus.recv();
        const DB_NAME = 'orynthia_sqlite_store';
        const STORE_NAME = 'snapshots';
        const DB_KEY = 'vault_sqlite_v1';

        function idbGet() {
            return new Promise((resolve) => {
                try {
                    const req = indexedDB.open(DB_NAME, 1);
                    req.onupgradeneeded = () => {
                        req.result.createObjectStore(STORE_NAME);
                    };
                    req.onsuccess = () => {
                        const tx = req.result.transaction(STORE_NAME, 'readonly');
                        const getReq = tx.objectStore(STORE_NAME).get(DB_KEY);
                        getReq.onsuccess = () => resolve(getReq.result || null);
                        getReq.onerror = () => resolve(null);
                    };
                    req.onerror = () => resolve(null);
                } catch (_) { resolve(null); }
            });
        }

        function idbSet(bytes) {
            return new Promise((resolve) => {
                try {
                    const req = indexedDB.open(DB_NAME, 1);
                    req.onupgradeneeded = () => {
                        req.result.createObjectStore(STORE_NAME);
                    };
                    req.onsuccess = () => {
                        const tx = req.result.transaction(STORE_NAME, 'readwrite');
                        tx.objectStore(STORE_NAME).put(bytes, DB_KEY);
                        tx.oncomplete = () => resolve(true);
                        tx.onerror = () => resolve(false);
                    };
                    req.onerror = () => resolve(false);
                } catch (_) { resolve(false); }
            });
        }

        window.__orynthiaPersistSqlite = async function() {
            if (!window.__orynthiaDb) return;
            const data = window.__orynthiaDb.export();
            await idbSet(data);
        };

        try {
            if (!window.initSqlJs) {
                await new Promise((resolve, reject) => {
                    const s = document.createElement('script');
                    s.src = 'https://cdnjs.cloudflare.com/ajax/libs/sql.js/1.10.3/sql-wasm.js';
                    s.onload = resolve;
                    s.onerror = reject;
                    document.head.appendChild(s);
                });
            }
            const SQL = await window.initSqlJs({
                locateFile: (file) => `https://cdnjs.cloudflare.com/ajax/libs/sql.js/1.10.3/${file}`
            });
            const savedBytes = await idbGet();
            const db = savedBytes ? new SQL.Database(new Uint8Array(savedBytes)) : new SQL.Database();
            db.run(`
                PRAGMA foreign_keys = ON;
                CREATE TABLE IF NOT EXISTS notes (
                    id TEXT PRIMARY KEY,
                    title TEXT NOT NULL,
                    file_path TEXT UNIQUE NOT NULL,
                    doc_kind TEXT NOT NULL,
                    content TEXT NOT NULL,
                    updated_at TEXT NOT NULL
                );
                CREATE TABLE IF NOT EXISTS links (
                    id INTEGER PRIMARY KEY AUTOINCREMENT,
                    source_note_id TEXT NOT NULL,
                    target_note_id TEXT,
                    target_text TEXT NOT NULL,
                    link_type TEXT NOT NULL DEFAULT 'wikilink'
                );
                CREATE TABLE IF NOT EXISTS tags (
                    id INTEGER PRIMARY KEY AUTOINCREMENT,
                    name TEXT UNIQUE NOT NULL
                );
                CREATE TABLE IF NOT EXISTS note_tags (
                    note_id TEXT NOT NULL,
                    tag_id INTEGER NOT NULL,
                    PRIMARY KEY (note_id, tag_id)
                );
                CREATE TABLE IF NOT EXISTS recent_notes (
                    note_id TEXT PRIMARY KEY,
                    opened_at TEXT NOT NULL,
                    open_count INTEGER NOT NULL DEFAULT 1
                );
                CREATE TABLE IF NOT EXISTS settings (
                    key TEXT PRIMARY KEY,
                    value TEXT NOT NULL
                );
            `);
            window.__orynthiaDb = db;

            const countRes = db.exec("SELECT COUNT(*) FROM notes");
            const count = countRes.length ? countRes[0].values[0][0] : 0;
            if (count === 0) {
                const starter = JSON.parse(starterJson);
                const stmt = db.prepare(
                    "INSERT OR REPLACE INTO notes (id, title, file_path, doc_kind, content, updated_at) VALUES (?, ?, ?, ?, ?, datetime('now'))"
                );
                for (const n of starter) {
                    stmt.run([n.path, n.title, n.path, n.kind, n.content]);
                }
                stmt.free();
                await window.__orynthiaPersistSqlite();
            }

            const rows = db.exec("SELECT file_path, title, doc_kind, content FROM notes ORDER BY file_path");
            const notes = [];
            if (rows.length) {
                for (const r of rows[0].values) {
                    notes.push({ path: r[0], title: r[1], kind: r[2], content: r[3] });
                }
            }
            dioxus.send(JSON.stringify({ ok: true, notes }));
        } catch (err) {
            dioxus.send(JSON.stringify({ ok: false, notes: [] }));
        }
        "#,
    );
    let _ = eval.send(starter_json);
    if let Ok(resp) = eval.recv::<String>().await {
        #[derive(Deserialize)]
        struct InitResp {
            ok: bool,
            notes: Vec<WebNote>,
        }
        if let Ok(parsed) = serde_json::from_str::<InitResp>(&resp) {
            return (parsed.ok, parsed.notes);
        }
    }
    (false, Vec::new())
}

/// Sync the current notes table to the browser SQLite database and persist to IndexedDB.
pub fn sync_notes_to_sqlite(notes: &[WebNote]) {
    let Ok(json) = serde_json::to_string(notes) else {
        return;
    };
    let eval = document::eval(
        r#"
        const raw = await dioxus.recv();
        try {
            const db = window.__orynthiaDb;
            if (!db) return;
            const notes = JSON.parse(raw);
            db.run("BEGIN TRANSACTION;");
            db.run("DELETE FROM notes;");
            const stmt = db.prepare(
                "INSERT INTO notes (id, title, file_path, doc_kind, content, updated_at) VALUES (?, ?, ?, ?, ?, datetime('now'))"
            );
            for (const n of notes) {
                stmt.run([n.path, n.title, n.path, n.kind, n.content]);
            }
            stmt.free();
            db.run("COMMIT;");
            if (window.__orynthiaPersistSqlite) {
                await window.__orynthiaPersistSqlite();
            }
        } catch (_) {}
        "#,
    );
    let _ = eval.send(json);
}
