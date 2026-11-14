use serde::Serialize;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppError {
    pub code: String,
    pub message: String,
}

impl AppError {
    pub fn new(code: impl Into<String>, message: impl Into<String>) -> Self {
        Self {
            code: code.into(),
            message: message.into(),
        }
    }
}

impl std::fmt::Display for AppError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}: {}", self.code, self.message)
    }
}

impl std::error::Error for AppError {}

impl From<antropic_core::db::DbError> for AppError {
    fn from(value: antropic_core::db::DbError) -> Self {
        Self::new("db", value.to_string())
    }
}

impl From<rusqlite::Error> for AppError {
    fn from(value: rusqlite::Error) -> Self {
        Self::new("db", value.to_string())
    }
}

impl From<std::io::Error> for AppError {
    fn from(value: std::io::Error) -> Self {
        Self::new("io", value.to_string())
    }
}

impl From<crate::launch::LaunchError> for AppError {
    fn from(value: crate::launch::LaunchError) -> Self {
        Self::new("launch", value.to_string())
    }
}

impl From<crate::scan::ScanError> for AppError {
    fn from(value: crate::scan::ScanError) -> Self {
        Self::new("scan", value.to_string())
    }
}
