mod archive;
pub mod export;
pub mod import;
mod insert;
mod names;
mod resolve;
mod source;

use crate::utils::AppError;
use std::{fmt::Display, io};

const PACK_EXT: &str = ".pack";

fn pack_file(name: &str) -> String {
    format!("{name}{PACK_EXT}")
}

fn pack_name(file: &str) -> &str {
    file.strip_suffix(PACK_EXT).unwrap_or(file)
}

fn io_error(what: impl Display) -> impl FnOnce(io::Error) -> AppError {
    move |e| AppError::internal(format!("{what}: {e}"))
}
