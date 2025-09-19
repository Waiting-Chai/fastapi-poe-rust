//! 错误处理模块
//! 
//! 定义了SDK中使用的所有错误类型，提供统一的错误处理机制。
//! 使用thiserror库来简化错误类型的定义和实现。

use axum::{
    http::StatusCode,
    response::{IntoResponse, Response},
    Json,
};
use serde_json::json;
use thiserror::Error;

/// Poe SDK的主要错误类型
/// 
/// 涵盖了与Poe协议交互过程中可能出现的所有错误情况。
#[derive(Debug, Error)]
pub enum PoeError {
    /// 认证失败
    #[error("Authentication failed: {message}")]
    AuthenticationFailed { 
        /// 错误消息
        message: String 
    },
    
    /// 授权失败
    #[error("Authorization failed: {message}")]
    AuthorizationFailed { 
        /// 错误消息
        message: String 
    },
    
    /// 无效请求
    #[error("Invalid request: {message}")]
    InvalidRequest { 
        /// 错误消息
        message: String 
    },
    
    /// 不支持的请求类型
    #[error("Unsupported request type: {request_type}")]
    UnsupportedRequestType { 
        /// 请求类型
        request_type: String 
    },
    
    /// 验证错误
    #[error("Validation error: {message}")]
    ValidationError { 
        /// 错误消息
        message: String 
    },
    
    /// 配置错误
    #[error("Configuration error: {message}")]
    ConfigurationError { 
        /// 错误消息
        message: String 
    },
    
    /// 网络错误
    #[error("Network error: {message}")]
    NetworkError { 
        /// 错误消息
        message: String 
    },
    
    /// 超时错误
    #[error("Timeout error: {message}")]
    TimeoutError { 
        /// 错误消息
        message: String 
    },
    
    /// 解析错误
    #[error("Parse error: {message}")]
    ParseError { 
        /// 错误消息
        message: String 
    },
    
    /// 序列化错误
    #[error("Serialization error: {message}")]
    SerializationError { 
        /// 错误消息
        message: String 
    },
    
    /// 内部服务器错误
    #[error("Internal server error: {message}")]
    InternalServerError { 
        /// 错误消息
        message: String 
    },
    
    /// 服务不可用
    #[error("Service unavailable: {message}")]
    ServiceUnavailable { 
        /// 错误消息
        message: String 
    },
    
    /// 请求频率限制
    #[error("Rate limit exceeded: {message}")]
    RateLimitExceeded { 
        /// 错误消息
        message: String 
    },
    
    /// 资源未找到
    #[error("Resource not found: {resource}")]
    NotFound { 
        /// 资源名称
        resource: String 
    },
    
    /// 权限被拒绝
    #[error("Permission denied: {message}")]
    PermissionDenied { 
        /// 错误消息
        message: String 
    },
    
    /// 自定义错误
    #[error("Custom error: {message}")]
    Custom { 
        /// 错误消息
        message: String 
    },
}

/// 错误结果类型别名
pub type PoeResult<T> = Result<T, PoeError>;

/// 错误响应结构
#[derive(Debug, serde::Serialize)]
pub struct ErrorResponse {
    /// 错误代码
    pub error: String,
    /// 错误消息
    pub message: String,
    /// 错误详情（可选）
    pub details: Option<serde_json::Value>,
    /// 时间戳
    pub timestamp: u64,
}

impl PoeError {
    /// 创建认证错误
    pub fn authentication<S: Into<String>>(message: S) -> Self {
        Self::AuthenticationFailed {
            message: message.into(),
        }
    }

    /// 创建无效请求错误
    pub fn invalid_request<S: Into<String>>(message: S) -> Self {
        Self::InvalidRequest {
            message: message.into(),
        }
    }

    /// 创建验证错误
    pub fn validation<S: Into<String>>(message: S) -> Self {
        Self::ValidationError {
            message: message.into(),
        }
    }

    /// 创建超时错误
    pub fn timeout<S: Into<String>>(message: S) -> Self {
        Self::TimeoutError {
            message: message.into(),
        }
    }

    /// 创建网络错误
    pub fn network<S: Into<String>>(message: S) -> Self {
        Self::NetworkError {
            message: message.into(),
        }
    }

    /// 创建解析错误
    pub fn parse<S: Into<String>>(message: S) -> Self {
        Self::ParseError {
            message: message.into(),
        }
    }

    /// 创建不支持的请求类型错误
    pub fn unsupported_request_type<S: Into<String>>(request_type: S) -> Self {
        Self::UnsupportedRequestType {
            request_type: request_type.into(),
        }
    }

    /// 创建配置错误
    pub fn configuration<S: Into<String>>(message: S) -> Self {
        Self::ConfigurationError {
            message: message.into(),
        }
    }

    /// 创建内部服务器错误
    pub fn internal<S: Into<String>>(message: S) -> Self {
        Self::InternalServerError {
            message: message.into(),
        }
    }

    /// 创建服务不可用错误
    pub fn service_unavailable<S: Into<String>>(message: S) -> Self {
        Self::ServiceUnavailable {
            message: message.into(),
        }
    }

    /// 创建速率限制错误
    pub fn rate_limit_exceeded<S: Into<String>>(message: S) -> Self {
        Self::RateLimitExceeded {
            message: message.into(),
        }
    }

    /// 创建资源未找到错误
    pub fn not_found<S: Into<String>>(resource: S) -> Self {
        Self::NotFound {
            resource: resource.into(),
        }
    }

    /// 创建权限不足错误
    pub fn permission_denied<S: Into<String>>(message: S) -> Self {
        Self::PermissionDenied {
            message: message.into(),
        }
    }

    /// 创建自定义错误
    pub fn custom<S: Into<String>>(message: S) -> Self {
        Self::Custom {
            message: message.into(),
        }
    }

    /// 获取错误代码
    pub fn error_code(&self) -> &'static str {
        match self {
            Self::AuthenticationFailed { .. } => "AUTHENTICATION_FAILED",
            Self::AuthorizationFailed { .. } => "AUTHORIZATION_FAILED",
            Self::InvalidRequest { .. } => "INVALID_REQUEST",
            Self::UnsupportedRequestType { .. } => "UNSUPPORTED_REQUEST_TYPE",
            Self::ValidationError { .. } => "VALIDATION_ERROR",
            Self::ConfigurationError { .. } => "CONFIGURATION_ERROR",
            Self::NetworkError { .. } => "NETWORK_ERROR",
            Self::TimeoutError { .. } => "TIMEOUT_ERROR",
            Self::ParseError { .. } => "PARSE_ERROR",
            Self::SerializationError { .. } => "SERIALIZATION_ERROR",
            Self::InternalServerError { .. } => "INTERNAL_SERVER_ERROR",
            Self::ServiceUnavailable { .. } => "SERVICE_UNAVAILABLE",
            Self::RateLimitExceeded { .. } => "RATE_LIMIT_EXCEEDED",
            Self::NotFound { .. } => "NOT_FOUND",
            Self::PermissionDenied { .. } => "PERMISSION_DENIED",
            Self::Custom { .. } => "CUSTOM_ERROR",
        }
    }

    /// 获取HTTP状态码
    pub fn status_code(&self) -> StatusCode {
        match self {
            Self::AuthenticationFailed { .. } => StatusCode::UNAUTHORIZED,
            Self::AuthorizationFailed { .. } => StatusCode::FORBIDDEN,
            Self::InvalidRequest { .. } => StatusCode::BAD_REQUEST,
            Self::UnsupportedRequestType { .. } => StatusCode::BAD_REQUEST,
            Self::ValidationError { .. } => StatusCode::BAD_REQUEST,
            Self::ConfigurationError { .. } => StatusCode::INTERNAL_SERVER_ERROR,
            Self::NetworkError { .. } => StatusCode::BAD_GATEWAY,
            Self::TimeoutError { .. } => StatusCode::REQUEST_TIMEOUT,
            Self::ParseError { .. } => StatusCode::BAD_REQUEST,
            Self::SerializationError { .. } => StatusCode::BAD_REQUEST,
            Self::InternalServerError { .. } => StatusCode::INTERNAL_SERVER_ERROR,
            Self::ServiceUnavailable { .. } => StatusCode::SERVICE_UNAVAILABLE,
            Self::RateLimitExceeded { .. } => StatusCode::TOO_MANY_REQUESTS,
            Self::NotFound { .. } => StatusCode::NOT_FOUND,
            Self::PermissionDenied { .. } => StatusCode::FORBIDDEN,
            Self::Custom { .. } => StatusCode::INTERNAL_SERVER_ERROR,
        }
    }

    /// 是否为客户端错误
    pub fn is_client_error(&self) -> bool {
        matches!(
            self,
            Self::AuthenticationFailed { .. }
                | Self::AuthorizationFailed { .. }
                | Self::InvalidRequest { .. }
                | Self::UnsupportedRequestType { .. }
                | Self::ValidationError { .. }
                | Self::ParseError { .. }
                | Self::SerializationError { .. }
                | Self::NotFound { .. }
                | Self::PermissionDenied { .. }
        )
    }

    /// 是否为服务器错误
    pub fn is_server_error(&self) -> bool {
        !self.is_client_error()
    }

    /// 转换为错误响应
    pub fn to_error_response(&self) -> ErrorResponse {
        ErrorResponse {
            error: self.error_code().to_string(),
            message: self.to_string(),
            details: None,
            timestamp: std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap_or_default()
                .as_secs(),
        }
    }
}

/// 为PoeError实现IntoResponse trait，使其可以直接作为axum响应返回
impl IntoResponse for PoeError {
    fn into_response(self) -> Response {
        let status = self.status_code();
        let error_response = self.to_error_response();
        
        tracing::error!(
            error_code = error_response.error,
            message = error_response.message,
            status_code = %status,
            "Request failed with error"
        );

        (status, Json(json!(error_response))).into_response()
    }
}

/// 从字符串创建PoeError的便利实现
impl From<String> for PoeError {
    fn from(message: String) -> Self {
        Self::Custom { message }
    }
}

impl From<&str> for PoeError {
    fn from(message: &str) -> Self {
        Self::Custom {
            message: message.to_string(),
        }
    }
}

/// 错误处理工具函数
pub mod utils {
    use super::*;

    /// 验证响应大小
    pub fn validate_response_size(size: usize, max_size: usize) -> PoeResult<()> {
        if size > max_size {
            Err(PoeError::invalid_request(format!(
                "Response too large: {} bytes (max: {})",
                size, max_size
            )))
        } else {
            Ok(())
        }
    }

    /// 验证事件数量
    pub fn validate_event_count(count: usize, max_count: usize) -> PoeResult<()> {
        if count > max_count {
            Err(PoeError::invalid_request(format!(
                "Too many events: {} (max: {})",
                count, max_count
            )))
        } else {
            Ok(())
        }
    }

    /// 包装内部错误
    pub fn wrap_internal_error<E: std::error::Error>(error: E) -> PoeError {
        PoeError::internal(format!("Internal error: {}", error))
    }

    /// 记录并返回错误
    pub fn log_and_return_error<T>(error: PoeError) -> PoeResult<T> {
        tracing::error!(
            error_code = error.error_code(),
            message = %error,
            "Operation failed"
        );
        Err(error)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_error_creation() {
        let auth_error = PoeError::authentication("Invalid token");
        assert_eq!(auth_error.error_code(), "AUTHENTICATION_FAILED");
        assert_eq!(auth_error.status_code(), StatusCode::UNAUTHORIZED);
        assert!(auth_error.is_client_error());
    }

    #[test]
    fn test_error_response_conversion() {
        let error = PoeError::invalid_request("Missing field");
        let response = error.to_error_response();
        assert_eq!(response.error, "INVALID_REQUEST");
        assert!(response.message.contains("Missing field"));
    }

    #[test]
    fn test_validation_utils() {
        use utils::*;
        
        // 测试响应大小验证
        assert!(validate_response_size(1000, 2000).is_ok());
        assert!(validate_response_size(3000, 2000).is_err());
        
        // 测试事件数量验证
        assert!(validate_event_count(50, 100).is_ok());
        assert!(validate_event_count(150, 100).is_err());
    }
}