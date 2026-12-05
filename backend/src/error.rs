use axum::{
    http::StatusCode,
    response::{IntoResponse, Response},
    Json,
};
use serde::Serialize;

#[derive(Debug, thiserror::Error)]
pub enum AppError {
    #[error("Lỗi cơ sở dữ liệu")]
    Database(#[from] sqlx::Error),
    #[error("Lỗi hệ thống")]
    Internal,
    #[error("Thông tin không hợp lệ")]
    BadRequest(&'static str),
    #[error("Bạn chưa đăng nhập")]
    Unauthorized,
    #[error("Tài khoản đã tồn tại")]
    Conflict,
}

#[derive(Serialize)]
struct ErrorEnvelope {
    error: ErrorBody,
}
#[derive(Serialize)]
struct ErrorBody {
    code: &'static str,
    message: String,
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let (status, code) = match self {
            Self::Database(_) | Self::Internal => {
                (StatusCode::INTERNAL_SERVER_ERROR, "INTERNAL_ERROR")
            }
            Self::BadRequest(_) => (StatusCode::BAD_REQUEST, "VALIDATION_ERROR"),
            Self::Unauthorized => (StatusCode::UNAUTHORIZED, "UNAUTHORIZED"),
            Self::Conflict => (StatusCode::CONFLICT, "CONFLICT"),
        };
        let message = match &self {
            Self::Database(_) | Self::Internal => "Đã có lỗi xảy ra. Vui lòng thử lại.".to_owned(),
            _ => self.to_string(),
        };
        (
            status,
            Json(ErrorEnvelope {
                error: ErrorBody { code, message },
            }),
        )
            .into_response()
    }
}
