use dock_backend::{ChatMessage, MessageRole};
use ignore::WalkBuilder;
use rusqlite::{params, Connection};
use std::path::{Path, PathBuf};

/// Summary of a persisted chat session stored in SQLite.
#[derive(Debug, Clone)]
pub struct SessionRecord {
    pub id: i64,
    pub project_path: String,
    pub title: String,
    pub updated_at: String,
}

/// Full-text search hit from SQLite FTS5 conversation history.
#[derive(Debug, Clone)]
pub struct HistoryHit {
    pub session_id: i64,
    pub session_title: String,
    pub role: String,
    pub snippet: String,
}

/// Workspace file entry for `@` file autocomplete.
#[derive(Debug, Clone)]
pub struct WorkspaceFileEntry {
    pub rel_path: String,
    pub is_dir: bool,
}

/// Fast workspace text match for `Ctrl+K` search.
#[derive(Debug, Clone)]
pub struct FileHit {
    pub rel_path: String,
    pub line_no: usize,
    pub preview: String,
}

/// Crash-safe bundled SQLite + FTS5 persistent session store (0 external DLLs).
pub struct SessionStore {
    conn: Connection,
}

impl SessionStore {
    /// Opens or creates the SQLite database at `db_path` with WAL + FTS5 enabled.
    pub fn open(db_path: &Path) -> Result<Self, rusqlite::Error> {
        if let Some(parent) = db_path.parent() {
            let _ = std::fs::create_dir_all(parent);
            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                let _ = std::fs::set_permissions(parent, std::fs::Permissions::from_mode(0o700));
            }
        }
        let conn = Connection::open(db_path)?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let _ = std::fs::set_permissions(db_path, std::fs::Permissions::from_mode(0o600));
        }
        conn.execute_batch(
            "PRAGMA journal_mode = WAL;
             CREATE TABLE IF NOT EXISTS sessions (
                 id INTEGER PRIMARY KEY AUTOINCREMENT,
                 project_path TEXT NOT NULL,
                 title TEXT NOT NULL,
                 updated_at TEXT NOT NULL DEFAULT (datetime('now'))
             );
             CREATE TABLE IF NOT EXISTS messages (
                 id INTEGER PRIMARY KEY AUTOINCREMENT,
                 session_id INTEGER NOT NULL,
                 role TEXT NOT NULL,
                 content TEXT NOT NULL,
                 created_at TEXT NOT NULL DEFAULT (datetime('now')),
                 FOREIGN KEY(session_id) REFERENCES sessions(id) ON DELETE CASCADE
             );
             CREATE VIRTUAL TABLE IF NOT EXISTS messages_fts USING fts5(
                 content,
                 session_id UNINDEXED,
                 role UNINDEXED
             );",
        )?;
        Ok(Self { conn })
    }

    /// Opens the default user-local database (`~/.gemini-dock/sessions.db`).
    pub fn open_default() -> Result<Self, rusqlite::Error> {
        let base = dirs::data_local_dir()
            .or_else(dirs::home_dir)
            .unwrap_or_else(|| PathBuf::from("."));
        Self::open(&base.join("gemini-dock").join("sessions.db"))
    }

    /// Creates a new session with an auto-summarized title from the first prompt.
    pub fn create_session(
        &self,
        project_path: &Path,
        first_prompt: &str,
    ) -> Result<i64, rusqlite::Error> {
        let title = summarize_title(first_prompt);
        self.conn.execute(
            "INSERT INTO sessions (project_path, title) VALUES (?1, ?2)",
            params![project_path.display().to_string(), title],
        )?;
        Ok(self.conn.last_insert_rowid())
    }

    /// Persists a message immediately (crash-safe) and indexes it in FTS5.
    pub fn append_message(
        &self,
        session_id: i64,
        role: MessageRole,
        content: &str,
    ) -> Result<(), rusqlite::Error> {
        let role_str = match role {
            MessageRole::System => "system",
            MessageRole::User => "user",
            MessageRole::Assistant => "assistant",
            MessageRole::Tool => "tool",
        };
        self.conn.execute(
            "INSERT INTO messages (session_id, role, content) VALUES (?1, ?2, ?3)",
            params![session_id, role_str, content],
        )?;
        self.conn.execute(
            "INSERT INTO messages_fts (content, session_id, role) VALUES (?1, ?2, ?3)",
            params![content, session_id, role_str],
        )?;
        self.conn.execute(
            "UPDATE sessions SET updated_at = datetime('now') WHERE id = ?1",
            params![session_id],
        )?;
        Ok(())
    }

    /// Lists recent sessions for a given project path (most recent first).
    pub fn list_sessions(
        &self,
        project_path: &Path,
        limit: usize,
    ) -> Result<Vec<SessionRecord>, rusqlite::Error> {
        let mut stmt = self.conn.prepare(
            "SELECT id, project_path, title, updated_at
             FROM sessions
             WHERE project_path = ?1
             ORDER BY id DESC
             LIMIT ?2",
        )?;
        let rows = stmt.query_map(
            params![project_path.display().to_string(), limit as i64],
            |r| {
                Ok(SessionRecord {
                    id: r.get(0)?,
                    project_path: r.get(1)?,
                    title: r.get(2)?,
                    updated_at: r.get(3)?,
                })
            },
        )?;
        let mut out = Vec::new();
        for row in rows.flatten() {
            out.push(row);
        }
        Ok(out)
    }

    /// Loads all messages belonging to `session_id`.
    pub fn load_messages(&self, session_id: i64) -> Result<Vec<ChatMessage>, rusqlite::Error> {
        let mut stmt = self
            .conn
            .prepare("SELECT role, content FROM messages WHERE session_id = ?1 ORDER BY id ASC")?;
        let rows = stmt.query_map(params![session_id], |r| {
            let role_s: String = r.get(0)?;
            let content: String = r.get(1)?;
            let role = match role_s.as_str() {
                "system" => MessageRole::System,
                "user" => MessageRole::User,
                "tool" => MessageRole::Tool,
                _ => MessageRole::Assistant,
            };
            Ok(ChatMessage { role, content })
        })?;
        let mut out = Vec::new();
        for row in rows.flatten() {
            out.push(row);
        }
        Ok(out)
    }

    /// Sub-50ms FTS5 full-text search across past conversations.
    pub fn search_history(
        &self,
        query: &str,
        limit: usize,
    ) -> Result<Vec<HistoryHit>, rusqlite::Error> {
        let cleaned = query.trim().replace('"', "");
        if cleaned.is_empty() {
            return Ok(Vec::new());
        }
        let fts_q = format!("\"{cleaned}\"*");
        let mut stmt = self.conn.prepare(
            "SELECT m.session_id, COALESCE(s.title, 'Session'), m.role,
                    snippet(messages_fts, 0, '[', ']', '...', 12)
             FROM messages_fts m
             LEFT JOIN sessions s ON s.id = m.session_id
             WHERE messages_fts MATCH ?1
             LIMIT ?2",
        )?;
        let rows = stmt.query_map(params![fts_q, limit as i64], |r| {
            Ok(HistoryHit {
                session_id: r.get(0)?,
                session_title: r.get(1)?,
                role: r.get(2)?,
                snippet: r.get(3)?,
            })
        })?;
        let mut out = Vec::new();
        for row in rows.flatten() {
            out.push(row);
        }
        Ok(out)
    }
}

fn summarize_title(prompt: &str) -> String {
    let first_line = prompt.lines().next().unwrap_or("New Chat").trim();
    let chars: String = first_line.chars().take(48).collect();
    if chars.is_empty() {
        "New Chat".to_string()
    } else if first_line.chars().count() > 48 {
        format!("{chars}...")
    } else {
        chars
    }
}

/// Scans workspace files/folders respecting `.gitignore` via `ignore::WalkBuilder` for `@` autocomplete.
pub fn list_workspace_entries(root: &Path, max_entries: usize) -> Vec<WorkspaceFileEntry> {
    let mut out = Vec::new();
    for entry in WalkBuilder::new(root)
        .max_depth(Some(5))
        .hidden(false)
        .filter_entry(|e| {
            let name = e.file_name().to_string_lossy();
            name != ".git" && name != "target" && name != "node_modules"
        })
        .build()
        .flatten()
    {
        if entry.path() == root {
            continue;
        }
        if let Ok(rel) = entry.path().strip_prefix(root) {
            out.push(WorkspaceFileEntry {
                rel_path: rel.display().to_string().replace('\\', "/"),
                is_dir: entry.file_type().is_some_and(|ft| ft.is_dir()),
            });
            if out.len() >= max_entries {
                break;
            }
        }
    }
    out.sort_by(|a, b| a.rel_path.cmp(&b.rel_path));
    out
}

/// Fast local workspace text search using `ignore::WalkBuilder` for `Ctrl+K`.
pub fn search_workspace_files(root: &Path, query: &str, max_hits: usize) -> Vec<FileHit> {
    let never = std::sync::atomic::AtomicBool::new(false);
    search_workspace_files_cancellable(root, query, max_hits, &never)
}

const SKIP_SEARCH_DIRS: &[&str] = &[
    ".git",
    "target",
    "node_modules",
    "dist",
    "build",
    ".venv",
    "venv",
    "__pycache__",
    ".next",
    ".cache",
];

const BINARY_SEARCH_EXTS: &[&str] = &[
    "png", "jpg", "jpeg", "gif", "webp", "bmp", "ico", "pdf", "zip", "tar", "gz", "7z", "rar",
    "exe", "dll", "pdb", "so", "dylib", "wasm", "ttf", "ttc", "otf", "woff", "woff2", "mp4", "mp3",
    "wav", "bin", "db", "sqlite", "sqlite3",
];

/// Bounded, cancellable local workspace text search safe for background `Ctrl+K` threads.
pub fn search_workspace_files_cancellable(
    root: &Path,
    query: &str,
    max_hits: usize,
    cancel: &std::sync::atomic::AtomicBool,
) -> Vec<FileHit> {
    const MAX_FILES_SCANNED: usize = 2_000;
    const MAX_FILE_BYTES: u64 = 256 * 1024;

    let q = query.trim().to_ascii_lowercase();
    if q.is_empty() || max_hits == 0 {
        return Vec::new();
    }
    let mut hits = Vec::new();
    let mut scanned_files = 0usize;
    for entry in WalkBuilder::new(root)
        .max_depth(Some(6))
        .filter_entry(|e| {
            let name = e.file_name().to_string_lossy();
            !SKIP_SEARCH_DIRS.contains(&name.as_ref())
        })
        .build()
        .flatten()
    {
        if cancel.load(std::sync::atomic::Ordering::Relaxed) {
            break;
        }
        if !entry.file_type().is_some_and(|ft| ft.is_file()) {
            continue;
        }
        if is_likely_binary_ext(entry.path()) {
            continue;
        }
        scanned_files += 1;
        if scanned_files > MAX_FILES_SCANNED {
            break;
        }
        let Ok(meta) = entry.metadata() else {
            continue;
        };
        if meta.len() > MAX_FILE_BYTES {
            continue;
        }
        let Ok(content) = std::fs::read_to_string(entry.path()) else {
            continue;
        };
        let rel = entry
            .path()
            .strip_prefix(root)
            .map(|p| p.display().to_string().replace('\\', "/"))
            .unwrap_or_else(|_| entry.path().display().to_string());
        for (idx, line) in content.lines().enumerate() {
            if line.to_ascii_lowercase().contains(&q) {
                hits.push(FileHit {
                    rel_path: rel.clone(),
                    line_no: idx + 1,
                    preview: line.trim().chars().take(120).collect(),
                });
                if hits.len() >= max_hits {
                    return hits;
                }
            }
        }
    }
    hits
}

fn is_likely_binary_ext(path: &Path) -> bool {
    let Some(ext) = path.extension().and_then(|e| e.to_str()) else {
        return false;
    };
    let lower = ext.to_ascii_lowercase();
    BINARY_SEARCH_EXTS.contains(&lower.as_str())
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn sqlite_fts5_persists_and_searches_sessions() {
        let dir = tempdir().expect("tempdir");
        let store = SessionStore::open(&dir.path().join("test.db")).expect("open db");
        let sid = store
            .create_session(dir.path(), "Fix Windows frameless resize border in egui")
            .expect("create");
        store
            .append_message(sid, MessageRole::User, "Fix BeginResize on 6px border")
            .expect("append user");
        store
            .append_message(
                sid,
                MessageRole::Assistant,
                "Implemented ViewportCommand::BeginResize for all 8 edges.",
            )
            .expect("append assistant");

        let sessions = store.list_sessions(dir.path(), 10).expect("list");
        assert_eq!(sessions.len(), 1);
        assert!(sessions[0].title.contains("Fix Windows frameless"));

        let hits = store.search_history("BeginResize", 10).expect("fts5");
        assert!(!hits.is_empty());
        assert_eq!(hits[0].session_id, sid);
    }

    #[test]
    fn workspace_search_finds_matching_lines() {
        let dir = tempdir().expect("tempdir");
        std::fs::write(
            dir.path().join("demo.rs"),
            "fn main() {\n    println!(\"gemini-dock\");\n}\n",
        )
        .expect("write");
        let hits = search_workspace_files(dir.path(), "gemini-dock", 10);
        assert_eq!(hits.len(), 1);
        assert_eq!(hits[0].line_no, 2);
    }
}
