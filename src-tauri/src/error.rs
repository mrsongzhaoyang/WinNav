use serde::Serialize;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum AppError {
    #[error("{0}")]
    Message(String),
    #[error("路径不存在，请检查后重试")]
    PathNotFound,
    #[error("无法识别的链接或路径")]
    InvalidInput,
    #[error("导入失败：文件格式无效")]
    InvalidImport,
    #[error("该链接/路径已存在")]
    AlreadyExists,
}

impl AppError {
    pub fn msg(s: impl Into<String>) -> Self {
        AppError::Message(s.into())
    }
}

#[derive(Debug, Serialize)]
pub struct ErrorPayload {
    pub code: String,
    pub message: String,
}

impl From<AppError> for String {
    fn from(e: AppError) -> Self {
        e.to_string()
    }
}

impl AppError {
    pub fn code(&self) -> &'static str {
        match self {
            AppError::PathNotFound => "PATH_NOT_FOUND",
            AppError::InvalidInput => "INVALID_INPUT",
            AppError::InvalidImport => "INVALID_IMPORT",
            AppError::AlreadyExists => "ALREADY_EXISTS",
            AppError::Message(_) => "ERROR",
        }
    }
}

pub type AppResult<T> = Result<T, AppError>;
