use dioxus::prelude::*;
use serde::{Deserialize, Serialize};

use crate::state::WebNote;

/// Single-vault payload persisted in browser IndexedDB.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WebVault {
    pub name: String,
    pub notes: Vec<WebNote>,
}

/// Initialize browser IndexedDB (`orynthia_web_db`) and load the single persisted vault, if any.
pub async fn init_web_indexeddb() -> (bool, Option<WebVault>) {
    let mut eval = document::eval(
        r#"
        const DB_NAME = 'orynthia_web_db';
        const STORE_NAME = 'vault';
        const VAULT_KEY = 'active_vault';

        function openDb() {
            return new Promise((resolve, reject) => {
                const req = indexedDB.open(DB_NAME, 1);
                req.onupgradeneeded = () => {
                    const db = req.result;
                    if (!db.objectStoreNames.contains(STORE_NAME)) {
                        db.createObjectStore(STORE_NAME);
                    }
                };
                req.onsuccess = () => resolve(req.result);
                req.onerror = () => reject(req.error);
            });
        }

        function idbGet(db) {
            return new Promise((resolve) => {
                try {
                    const tx = db.transaction(STORE_NAME, 'readonly');
                    const get = tx.objectStore(STORE_NAME).get(VAULT_KEY);
                    get.onsuccess = () => resolve(get.result || null);
                    get.onerror = () => resolve(null);
                } catch (_) {
                    resolve(null);
                }
            });
        }

        function idbPut(db, value) {
            return new Promise((resolve) => {
                try {
                    const tx = db.transaction(STORE_NAME, 'readwrite');
                    tx.objectStore(STORE_NAME).put(value, VAULT_KEY);
                    tx.oncomplete = () => resolve(true);
                    tx.onerror = () => resolve(false);
                } catch (_) {
                    resolve(false);
                }
            });
        }

        try {
            const db = await openDb();
            window.__orynthiaSaveVault = async (jsonStr) => {
                await idbPut(db, jsonStr);
                try { localStorage.setItem('orynthia_web_vault_v2', jsonStr); } catch (_) {}
            };
            let stored = await idbGet(db);
            if (!stored) {
                try { stored = localStorage.getItem('orynthia_web_vault_v2'); } catch (_) {}
            }
            dioxus.send({ ok: true, vaultJson: stored || null });
        } catch (err) {
            let fallback = null;
            try { fallback = localStorage.getItem('orynthia_web_vault_v2'); } catch (_) {}
            dioxus.send({ ok: false, vaultJson: fallback });
        }
        "#,
    );

    #[derive(Deserialize)]
    struct InitReply {
        ok: bool,
        #[serde(rename = "vaultJson")]
        vault_json: Option<String>,
    }

    match eval.recv::<InitReply>().await {
        Ok(reply) => {
            let vault = reply
                .vault_json
                .and_then(|raw| serde_json::from_str::<WebVault>(&raw).ok());
            (reply.ok, vault)
        }
        Err(_) => (false, None),
    }
}

/// Persist the single web vault (name + notes) to IndexedDB and localStorage fallback.
pub fn save_web_vault(vault: &WebVault) {
    let Ok(json) = serde_json::to_string(vault) else {
        return;
    };
    let eval = document::eval(
        r#"
        const jsonStr = await dioxus.recv();
        try {
            if (window.__orynthiaSaveVault) {
                await window.__orynthiaSaveVault(jsonStr);
            } else {
                localStorage.setItem('orynthia_web_vault_v2', jsonStr);
            }
        } catch (_) {}
        "#,
    );
    let _ = eval.send(json);
}
