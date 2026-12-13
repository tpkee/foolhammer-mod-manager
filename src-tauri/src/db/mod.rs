pub mod models;
pub mod schema;

use crate::utils::{AppError, path::generate_store_path};
use diesel::{
    connection::SimpleConnection,
    prelude::*,
    result::{DatabaseErrorKind, Error},
    sqlite::SqliteConnection,
};
use diesel_migrations::{EmbeddedMigrations, MigrationHarness, embed_migrations};
use std::{
    path::Path,
    sync::{Mutex, MutexGuard, PoisonError},
};

const MIGRATIONS: EmbeddedMigrations = embed_migrations!();

pub struct Db(Mutex<SqliteConnection>);

impl Db {
    pub fn open(path: &str) -> Result<Self, AppError> {
        let mut conn = SqliteConnection::establish(path).map_err(|e| {
            AppError::internal(format!("Could not open the database at {path}: {e}"))
        })?;
        conn.batch_execute(
            "PRAGMA foreign_keys = ON; PRAGMA journal_mode = WAL; PRAGMA busy_timeout = 5000;",
        )?;
        conn.run_pending_migrations(MIGRATIONS)
            .map_err(|e| AppError::internal(format!("Database migration failed: {e}")))?;
        Ok(Self(Mutex::new(conn)))
    }

    pub fn open_for_app(app_handle: &tauri::AppHandle) -> Result<Self, AppError> {
        let path = generate_store_path(app_handle, "foolhammer.db");
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir).map_err(|e| {
                AppError::internal(format!("Failed to create {}: {e}", dir.display()))
            })?;
        }
        Self::open(&path_text(&path)?)
    }

    pub fn conn(&self) -> MutexGuard<'_, SqliteConnection> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

impl From<Error> for AppError {
    fn from(e: Error) -> Self {
        match e {
            Error::NotFound => AppError::not_found("Not found"),
            Error::DatabaseError(DatabaseErrorKind::UniqueViolation, info) => {
                AppError::conflict(info.message().to_string())
            }
            // A row refers to one that doesn't exist (a deleted group, an unknown game…).
            Error::DatabaseError(DatabaseErrorKind::ForeignKeyViolation, info) => {
                AppError::not_found(info.message().to_string())
            }
            e => AppError::internal(format!("Database error: {e}")),
        }
    }
}

pub fn found(rows: usize) -> Result<(), AppError> {
    if rows == 0 {
        Err(AppError::not_found("Not found"))
    } else {
        Ok(())
    }
}

pub fn parse_uuid(text: &str) -> Result<uuid::Uuid, AppError> {
    uuid::Uuid::parse_str(text)
        .map_err(|e| AppError::internal(format!("Bad id '{text}' in the database: {e}")))
}

pub fn path_text(path: &Path) -> Result<String, AppError> {
    path.to_str()
        .map(str::to_owned)
        .ok_or_else(|| AppError::internal(format!("Path is not valid UTF-8: {}", path.display())))
}
