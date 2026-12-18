use tauri::Emitter;
use ureq::Body;

pub mod custom_macro;
pub mod folder_watcher;
pub mod path;
pub mod steam;
pub mod steam_client;

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, specta::Type)]
pub enum ErrorCode {
    InvalidInput = 400,
    NotFound = 404,
    InternalError = 500,
    Conflict = 409,
}

/// The error commands return to the frontend: a code to branch on and a message that
/// says what actually went wrong. Serialized as `{ "code": "NotFound", "message": "..." }`.
#[derive(Debug, Clone, serde::Serialize, specta::Type)]
pub struct AppError {
    pub code: ErrorCode,
    pub message: String,
}

impl AppError {
    pub fn new(code: ErrorCode, message: impl Into<String>) -> Self {
        let error = Self {
            code,
            message: message.into(),
        };
        if code == ErrorCode::InternalError {
            log::error!("{}", error.message);
        }
        error
    }

    pub fn not_found(message: impl Into<String>) -> Self {
        Self::new(ErrorCode::NotFound, message)
    }

    pub fn conflict(message: impl Into<String>) -> Self {
        Self::new(ErrorCode::Conflict, message)
    }

    pub fn invalid(message: impl Into<String>) -> Self {
        Self::new(ErrorCode::InvalidInput, message)
    }

    pub fn internal(message: impl Into<String>) -> Self {
        Self::new(ErrorCode::InternalError, message)
    }
}

impl From<ErrorCode> for AppError {
    fn from(code: ErrorCode) -> Self {
        let message = match code {
            ErrorCode::InvalidInput => "Invalid input",
            ErrorCode::NotFound => "Not found",
            ErrorCode::Conflict => "Conflict",
            ErrorCode::InternalError => "Internal error",
        };
        Self {
            code,
            message: message.to_string(),
        }
    }
}

impl std::fmt::Display for AppError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{:?}: {}", self.code, self.message)
    }
}

impl std::error::Error for AppError {}

enum DownloadEvent {
    Error,
    Success,
    Start,
}

impl DownloadEvent {
    fn as_str(&self) -> &'static str {
        match self {
            DownloadEvent::Error => "error",
            DownloadEvent::Success => "success",
            DownloadEvent::Start => "start",
        }
    }
}

/// Blocking download; call it from a blocking context (e.g. `spawn_blocking`).
pub fn download(
    app_handle: &tauri::AppHandle,
    url: &str,
    name: &str,
) -> Result<ureq::http::Response<Body>, ureq::Error> {
    let emit = |e: DownloadEvent| {
        if let Err(err) = app_handle.emit(&format!("download/{}", name), e.as_str()) {
            log::warn!("Failed to emit download/{} event: {err}", name);
        }
    };

    log::info!("Downloading '{}' from {}", name, url);
    emit(DownloadEvent::Start);

    let config = ureq::Agent::config_builder()
        .timeout_connect(Some(std::time::Duration::from_secs(10)))
        .build();

    let agent = ureq::Agent::new_with_config(config);

    let res = agent.get(url).call();

    if let Err(e) = res {
        log::error!("Download '{}' failed: {:?}", name, e);
        emit(DownloadEvent::Error);
        return Err(e);
    }

    log::info!("Download '{}' completed", name);
    emit(DownloadEvent::Success);

    res
}
