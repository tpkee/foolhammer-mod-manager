pub mod models;
pub mod schema;

use crate::utils::{AppError, ErrorCode, path::generate_store_path};
use diesel::{
    connection::SimpleConnection,
    dsl::sql,
    expression::SqlLiteral,
    prelude::*,
    result::{DatabaseErrorKind, Error},
    sql_types::BigInt,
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
    pub fn open(path: &str) -> Result<Self, ErrorCode> {
        let mut conn = SqliteConnection::establish(path).map_err(|e| {
            log::error!("Could not open the database at {path}: {e}");
            ErrorCode::InternalError
        })?;
        conn.batch_execute(
            "PRAGMA foreign_keys = ON; PRAGMA journal_mode = WAL; PRAGMA busy_timeout = 5000;",
        )?;
        conn.run_pending_migrations(MIGRATIONS).map_err(|e| {
            log::error!("Database migration failed: {e}");
            ErrorCode::InternalError
        })?;
        Ok(Self(Mutex::new(conn)))
    }

    pub fn open_for_app(app_handle: &tauri::AppHandle) -> Result<Self, ErrorCode> {
        let path = generate_store_path(app_handle, "foolhammer.db");
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir).map_err(|e| {
                log::error!("Failed to create {}: {e}", dir.display());
                ErrorCode::InternalError
            })?;
        }
        Self::open(&path_text(&path)?)
    }

    pub fn conn(&self) -> MutexGuard<'_, SqliteConnection> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

impl From<Error> for ErrorCode {
    fn from(e: Error) -> Self {
        match e {
            Error::NotFound => ErrorCode::NotFound,
            Error::DatabaseError(
                DatabaseErrorKind::UniqueViolation | DatabaseErrorKind::ForeignKeyViolation,
                info,
            ) => {
                log::warn!("Database constraint violated: {}", info.message());
                ErrorCode::Conflict
            }
            e => {
                log::error!("Database error: {e}");
                ErrorCode::InternalError
            }
        }
    }
}

impl From<Error> for AppError {
    fn from(e: Error) -> Self {
        match e {
            Error::NotFound => AppError::not_found("Not found"),
            Error::DatabaseError(
                DatabaseErrorKind::UniqueViolation | DatabaseErrorKind::ForeignKeyViolation,
                info,
            ) => AppError::conflict(info.message().to_string()),
            e => AppError::internal(format!("Database error: {e}")),
        }
    }
}

pub fn found(rows: usize) -> Result<(), ErrorCode> {
    if rows == 0 {
        Err(ErrorCode::NotFound)
    } else {
        Ok(())
    }
}

/// Insertion order, for the lists the user can't reorder (profiles, groups, members, links).
pub fn rowid(table: &'static str) -> SqlLiteral<BigInt> {
    sql(match table {
        "groups" => "\"groups\".rowid",
        "profiles" => "profiles.rowid",
        "group_mods" => "group_mods.rowid",
        "profile_groups" => "profile_groups.rowid",
        other => unreachable!("no insertion order for {other}"),
    })
}

pub fn parse_uuid(text: &str) -> Result<uuid::Uuid, ErrorCode> {
    uuid::Uuid::parse_str(text).map_err(|e| {
        log::error!("Bad id '{text}' in the database: {e}");
        ErrorCode::InternalError
    })
}

pub fn path_text(path: &Path) -> Result<String, ErrorCode> {
    path.to_str().map(str::to_owned).ok_or_else(|| {
        log::error!("Path is not valid UTF-8: {}", path.display());
        ErrorCode::InternalError
    })
}
