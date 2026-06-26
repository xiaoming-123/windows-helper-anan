// 对话历史持久化（SQLite）；能力与记忆由 OpenClaw 负责
use std::path::PathBuf;
use std::sync::Mutex;

use chrono::Utc;
use rusqlite::{params, Connection};
use uuid::Uuid;

use crate::error::AppError;
use crate::types::StoredMessage;

const DEFAULT_CONV_ID: &str = "default";

pub struct MemoryStore {
    conn: Mutex<Connection>,
}

impl MemoryStore {
    pub fn open(db_path: PathBuf) -> Result<Self, AppError> {
        if let Some(parent) = db_path.parent() {
            std::fs::create_dir_all(parent)
                .map_err(|e| AppError::Storage(format!("创建数据目录失败: {e}")))?;
        }
        let conn = Connection::open(&db_path)
            .map_err(|e| AppError::Storage(format!("打开数据库失败: {e}")))?;
        conn.execute_batch(
            "
            PRAGMA journal_mode=WAL;
            CREATE TABLE IF NOT EXISTS conversation (
                id TEXT PRIMARY KEY,
                title TEXT,
                summary TEXT,
                create_time TEXT NOT NULL,
                update_time TEXT NOT NULL
            );
            CREATE TABLE IF NOT EXISTS message (
                id TEXT PRIMARY KEY,
                conversation_id TEXT NOT NULL,
                role TEXT NOT NULL,
                content TEXT NOT NULL,
                create_time TEXT NOT NULL
            );
            CREATE INDEX IF NOT EXISTS idx_message_conv_time
                ON message(conversation_id, create_time);
            CREATE TABLE IF NOT EXISTS audit_log (
                id TEXT PRIMARY KEY,
                tool_name TEXT NOT NULL,
                params_preview TEXT NOT NULL,
                risk_level TEXT NOT NULL,
                approved INTEGER NOT NULL,
                reason TEXT NOT NULL,
                create_time TEXT NOT NULL
            );
            CREATE INDEX IF NOT EXISTS idx_audit_time ON audit_log(create_time);
            ",
        )
        .map_err(|e| AppError::Storage(format!("初始化表结构失败: {e}")))?;

        let now = Utc::now().to_rfc3339();
        conn.execute(
            "INSERT OR IGNORE INTO conversation (id, title, summary, create_time, update_time)
             VALUES (?1, ?2, ?3, ?4, ?5)",
            params![DEFAULT_CONV_ID, "默认会话", "", now, now],
        )
        .map_err(|e| AppError::Storage(format!("初始化会话失败: {e}")))?;

        Ok(Self {
            conn: Mutex::new(conn),
        })
    }

    pub fn append_exchange(
        &self,
        user_input: &str,
        assistant_reply: &str,
    ) -> Result<(), AppError> {
        self.insert_message("user", user_input)?;
        self.insert_message("assistant", assistant_reply)?;
        self.touch_conversation()?;
        Ok(())
    }

    pub fn list_history(&self, limit: usize) -> Result<Vec<StoredMessage>, AppError> {
        let conn = self
            .conn
            .lock()
            .map_err(|_| AppError::Storage("数据库锁 poison".into()))?;
        let mut stmt = conn
            .prepare(
                "SELECT id, role, content, create_time FROM message
                 WHERE conversation_id = ?1
                 ORDER BY create_time DESC LIMIT ?2",
            )
            .map_err(|e| AppError::Storage(e.to_string()))?;
        let rows = stmt
            .query_map(params![DEFAULT_CONV_ID, limit as i64], |row| {
                Ok(StoredMessage {
                    id: row.get(0)?,
                    role: row.get(1)?,
                    content: row.get(2)?,
                    create_time: row.get(3)?,
                })
            })
            .map_err(|e| AppError::Storage(e.to_string()))?;
        let mut out: Vec<StoredMessage> = rows.filter_map(|r| r.ok()).collect();
        out.reverse();
        Ok(out)
    }

    pub fn append_audit(
        &self,
        tool_name: &str,
        params_preview: &str,
        risk_level: &str,
        approved: bool,
        reason: &str,
    ) -> Result<(), AppError> {
        let conn = self
            .conn
            .lock()
            .map_err(|_| AppError::Storage("数据库锁 poison".into()))?;
        conn.execute(
            "INSERT INTO audit_log (id, tool_name, params_preview, risk_level, approved, reason, create_time)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            params![
                Uuid::new_v4().to_string(),
                tool_name,
                params_preview.chars().take(4000).collect::<String>(),
                risk_level,
                if approved { 1 } else { 0 },
                reason,
                Utc::now().to_rfc3339()
            ],
        )
        .map_err(|e| AppError::Storage(e.to_string()))?;
        Ok(())
    }

    fn insert_message(&self, role: &str, content: &str) -> Result<(), AppError> {
        let conn = self
            .conn
            .lock()
            .map_err(|_| AppError::Storage("数据库锁 poison".into()))?;
        conn.execute(
            "INSERT INTO message (id, conversation_id, role, content, create_time)
             VALUES (?1, ?2, ?3, ?4, ?5)",
            params![
                Uuid::new_v4().to_string(),
                DEFAULT_CONV_ID,
                role,
                content,
                Utc::now().to_rfc3339()
            ],
        )
        .map_err(|e| AppError::Storage(e.to_string()))?;
        Ok(())
    }

    fn touch_conversation(&self) -> Result<(), AppError> {
        let conn = self
            .conn
            .lock()
            .map_err(|_| AppError::Storage("数据库锁 poison".into()))?;
        conn.execute(
            "UPDATE conversation SET update_time = ?1 WHERE id = ?2",
            params![Utc::now().to_rfc3339(), DEFAULT_CONV_ID],
        )
        .map_err(|e| AppError::Storage(e.to_string()))?;
        Ok(())
    }
}
