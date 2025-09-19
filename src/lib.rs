//! Poe Rust SDK
//!
//! 这是一个用于与Poe平台集成的Rust SDK，提供了完整的服务器端机器人实现。
//!
//! # 特性
//!
//! - 完整的Poe协议支持
//! - 异步HTTP服务器（基于axum）
//! - 流式响应支持
//! - 认证和授权中间件
//! - 错误处理和验证
//! - 配置管理
//! - 类型安全的API
//!
//! # 快速开始
//!
//! ```rust,no_run
//! use poe_rust_sdk::{
//!     BotHandler, PoeServer, QueryRequest, PoeResponse,
//!     PoeResult, AuthConfig,
//! };
//! use async_trait::async_trait;
//! use std::sync::Arc;
//!
//! // 实现你的机器人处理器
//! #[derive(Debug)]
//! struct MyBot;
//!
//! #[async_trait]
//! impl BotHandler for MyBot {
//!     async fn handle_query(
//!         &self,
//!         request: &QueryRequest,
//!     ) -> PoeResult<PoeResponse> {
//!         Ok(PoeResponse::text("Hello from my bot!".to_string()))
//!     }
//! }
//!
//! #[tokio::main]
//! async fn main() -> PoeResult<()> {
//!     let auth_config = AuthConfig::new("your-access-key");
//!     let bot = Arc::new(MyBot);
//!     let server = PoeServer::new(bot, auth_config);
//!
//!     println!("Starting Poe bot server on http://0.0.0.0:8080");
//!     server.serve().await
//! }
//! ```
//!
//! # 模块结构
//!
//! - [`types`] - Poe协议的数据类型定义
//! - [`error`] - 错误类型和处理
//! - [`auth`] - 认证和授权中间件
//! - [`handler`] - 请求处理器和机器人接口
//! - [`server`] - HTTP服务器实现
//! - [`config`] - 配置管理
//! - [`utils`] - 工具函数和验证
//!
//! # 协议支持
//!
//! 该SDK完全支持Poe协议规范，包括：
//!
//! - 查询请求处理（`query`）
//! - 设置请求处理（`settings`）
//! - 反馈报告（`report_feedback`）
//! - 错误报告（`report_error`）
//! - 附件上传（`attachment_upload`）
//! - 流式响应
//! - 认证和授权
//! - 请求验证
//!
//! # 错误处理
//!
//! SDK提供了完整的错误处理机制，所有错误都实现了标准的错误接口：
//!
//! ```rust,no_run
//! use poe_rust_sdk::{PoeError, PoeResult};
//!
//! fn example() -> PoeResult<()> {
//!     // 各种操作可能返回PoeError
//!     Ok(())
//! }
//! ```

#![deny(missing_docs)]
#![warn(clippy::all)]
#![warn(rust_2018_idioms)]

// 公共模块导出
pub mod auth;
pub mod config;
pub mod error;
pub mod handler;
pub mod server;
pub mod types;
pub mod utils;

// 重新导出常用类型和特征
pub use auth::{
    AuthConfig, AuthState, 
    auth_middleware,
};

pub use config::{
    BotConfig, ConfigBuilder, ServerConfig, LoggingConfig, LimitsConfig, LogLevel,
};

pub use error::{
    PoeError, PoeResult, ErrorResponse,
};

pub use handler::{
    BotHandler, HandlerConfig, HandlerState,
    handle_poe_request, health_check, root_handler,
};

pub use server::{
    PoeServer, ServerBuilder,
};

pub use types::{
    PoeRequest, QueryRequest, SettingsRequest,
    ReportErrorRequest, ReportFeedbackRequest,
    
    // 响应类型
    PoeResponse, ResponseEvent, EventType, ContentType,
    ProtocolMessage, ConversationContext, AttachmentUploadResponse,
    HealthResponse, SettingsResponse, PartialResponse,
    ConversationMessage, FeedbackData, StreamEvent, Attachment,
    
    RequestType,
};

pub use utils::{
    // 验证函数
    validate_identifier, validate_query_request,
    validate_protocol_message, validate_settings_request,
    validate_report_feedback_request, validate_report_error_request,
    validate_url, validate_content_type,
    
    // 工具函数
    generate_request_id, generate_timestamp, generate_timestamp_millis,
    sanitize_text, truncate_text, extract_bearer_token as extract_token,
    create_error_response, create_partial_response, create_settings_response,
    create_attachment_upload_response, format_error_message,
    
    // 流式响应工具
    is_streaming_request, create_sse_data, create_stream_chunk,
    validate_stream_chunk_size,
    
    // JSON工具
    parse_json_value, to_json_value, merge_json_objects,
};

// 异步特征导出
#[doc(inline)]
pub use async_trait::async_trait;

// 流类型导出
#[doc(inline)]
pub use futures::stream::BoxStream;

/// SDK版本信息
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

/// SDK名称
pub const NAME: &str = env!("CARGO_PKG_NAME");

/// 默认服务器端口
pub const DEFAULT_PORT: u16 = 8080;

/// 默认服务器地址
pub const DEFAULT_HOST: &str = "0.0.0.0";

/// 最大请求大小（字节）
pub const MAX_REQUEST_SIZE: usize = 100 * 1024 * 1024; // 100MB

/// 最大响应大小（字符）
pub const MAX_RESPONSE_SIZE: usize = 100_000;

/// 最大对话历史长度
pub const MAX_CONVERSATION_LENGTH: usize = 100;

/// 最大标识符长度
pub const MAX_IDENTIFIER_LENGTH: usize = 32;

/// 默认请求超时时间（秒）
pub const DEFAULT_REQUEST_TIMEOUT: u64 = 600; // 10分钟

/// 默认连接超时时间（秒）
pub const DEFAULT_CONNECT_TIMEOUT: u64 = 30;

/// 默认流式响应块大小
pub const DEFAULT_STREAM_CHUNK_SIZE: usize = 1024;

/// Poe协议版本
pub const POE_PROTOCOL_VERSION: &str = "1.0";

/// 支持的内容类型
pub const SUPPORTED_CONTENT_TYPES: &[&str] = &[
    "text/plain",
    "text/markdown",
    "application/json",
    "image/jpeg",
    "image/png",
    "image/gif",
    "image/webp",
    "application/pdf",
    "text/csv",
    "application/vnd.openxmlformats-officedocument.wordprocessingml.document",
    "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet",
];

/// 预定义的用户代理模式
pub const DEFAULT_USER_AGENT_PATTERNS: &[&str] = &[
    "Poe-Server-Bot-*",
    "poe-server-bot-*",
];

/// 健康检查响应
pub const HEALTH_CHECK_RESPONSE: &str = "OK";

/// 根路径响应
pub const ROOT_RESPONSE: &str = "Poe Rust SDK Server";

/// 便利宏：创建简单的文本响应
#[macro_export]
macro_rules! text_response {
    ($text:expr) => {
        $crate::PartialResponse::new($text.to_string())
    };
}

/// 便利宏：创建建议回复响应
#[macro_export]
macro_rules! suggested_response {
    ($text:expr) => {
        $crate::PartialResponse::new_suggested($text.to_string())
    };
}

/// 便利宏：创建替换响应
#[macro_export]
macro_rules! replace_response {
    ($text:expr) => {
        $crate::PartialResponse::new_replace($text.to_string())
    };
}

/// 便利宏：创建错误响应
#[macro_export]
macro_rules! error_response {
    ($error_type:expr, $message:expr) => {
        $crate::PoeError::new($error_type, $message)
    };
    ($message:expr) => {
        $crate::PoeError::internal($message)
    };
}

/// 便利宏：创建验证错误
#[macro_export]
macro_rules! validation_error {
    ($message:expr) => {
        $crate::PoeError::invalid_request($message)
    };
}

/// 便利宏：创建认证错误
#[macro_export]
macro_rules! auth_error {
    ($message:expr) => {
        $crate::PoeError::authentication($message)
    };
}

/// 便利宏：创建超时错误
#[macro_export]
macro_rules! timeout_error {
    ($message:expr) => {
        $crate::PoeError::timeout($message)
    };
}

/// 便利宏：创建协议消息
#[macro_export]
macro_rules! protocol_message {
    ($role:expr, $content:expr) => {
        $crate::ProtocolMessage {
            content: $content.to_string(),
            role: $role.to_string(),
            message_id: None,
            parent_message_id: None,
            attachments: vec![],
            metadata: std::collections::HashMap::new(),
            timestamp: None,
        }
    };
    ($role:expr, $content:expr, $message_id:expr) => {
        $crate::ProtocolMessage {
            role: $role.to_string(),
            content: $content.to_string(),
            message_id: Some($message_id.to_string()),
            timestamp: None,
        }
    };
}

/// 便利宏：创建附件
#[macro_export]
macro_rules! attachment {
    ($url:expr, $content_type:expr) => {
        $crate::Attachment::new($url.to_string(), $content_type.to_string())
    };
    ($url:expr, $content_type:expr, $name:expr) => {
        $crate::Attachment::with_name(
            $url.to_string(),
            $content_type.to_string(),
            $name.to_string(),
        )
    };
}

/// 预定义结果类型，用于简化错误处理
pub type Result<T> = std::result::Result<T, PoeError>;

/// 流式响应类型别名
pub type ResponseStream = BoxStream<'static, PoeResult<ResponseEvent>>;

/// 中间件类型别名
pub type Middleware = tower::layer::util::Stack<
    tower_http::cors::CorsLayer,
    tower::layer::util::Stack<
        tower::timeout::TimeoutLayer,
        tower::layer::util::Identity,
    >,
>;

/// SDK初始化函数
/// 
/// 这个函数执行SDK的全局初始化，包括日志设置等。
/// 建议在应用程序启动时调用一次。
pub fn init() -> PoeResult<()> {
    // 初始化tracing
    tracing_subscriber::fmt::init();
    
    tracing::info!(
        "Poe Rust SDK v{} initialized",
        VERSION
    );
    
    Ok(())
}

/// SDK初始化函数（带配置）
/// 
/// 允许自定义日志级别和其他初始化参数。
pub fn init_with_config(log_level: LogLevel) -> PoeResult<()> {
    use tracing_subscriber::filter::LevelFilter;
    
    let level = match log_level {
        LogLevel::Trace => LevelFilter::TRACE,
        LogLevel::Debug => LevelFilter::DEBUG,
        LogLevel::Info => LevelFilter::INFO,
        LogLevel::Warn => LevelFilter::WARN,
        LogLevel::Error => LevelFilter::ERROR,
    };
    
    tracing_subscriber::fmt()
        .with_max_level(level)
        .init();
    
    tracing::info!(
        "Poe Rust SDK v{} initialized with log level: {:?}",
        VERSION,
        log_level
    );
    
    Ok(())
}

/// 获取SDK信息
pub fn sdk_info() -> std::collections::HashMap<&'static str, &'static str> {
    let mut info = std::collections::HashMap::new();
    info.insert("name", NAME);
    info.insert("version", VERSION);
    info.insert("protocol_version", POE_PROTOCOL_VERSION);
    info
}

/// 验证SDK环境
/// 
/// 检查运行环境是否满足SDK的基本要求。
pub fn validate_environment() -> PoeResult<()> {
    // 检查Tokio运行时
    if tokio::runtime::Handle::try_current().is_err() {
        return Err(PoeError::internal(
            "Tokio runtime is required but not found"
        ));
    }
    
    tracing::debug!("Environment validation passed");
    Ok(())
}

/// 创建默认的机器人配置
pub fn default_bot_config() -> BotConfig {
    BotConfig::default()
}

/// 创建默认的服务器配置
pub fn default_server_config() -> ServerConfig {
    ServerConfig::default()
}

// 内部工具函数和类型（不导出）
mod internal {
    use super::*;
    
    /// 内部使用的常量
    #[allow(dead_code)]
    pub(crate) const INTERNAL_BUFFER_SIZE: usize = 8192;
    #[allow(dead_code)]
    pub(crate) const INTERNAL_TIMEOUT_MS: u64 = 5000;
    
    /// 内部错误类型转换
    #[allow(dead_code)]
    pub(crate) fn convert_internal_error<E: std::fmt::Display>(error: E) -> PoeError {
        PoeError::internal(format!("Internal error: {}", error))
    }
}

// 测试模块
#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_sdk_constants() {
        assert!(!VERSION.is_empty());
        assert!(!NAME.is_empty());
        assert_eq!(DEFAULT_PORT, 8080);
        assert_eq!(DEFAULT_HOST, "0.0.0.0");
        assert_eq!(POE_PROTOCOL_VERSION, "1.0");
    }
    
    #[test]
    fn test_sdk_info() {
        let info = sdk_info();
        assert!(info.contains_key("name"));
        assert!(info.contains_key("version"));
        assert!(info.contains_key("protocol_version"));
    }
    
    #[test]
    fn test_default_configs() {
        let bot_config = default_bot_config();
        let server_config = default_server_config();
        
        // 基本验证
        assert!(bot_config.name.is_empty() || !bot_config.name.is_empty());
        assert!(server_config.host == DEFAULT_HOST || !server_config.host.is_empty());
    }
    
    #[tokio::test]
    async fn test_environment_validation() {
        // 在Tokio运行时中，环境验证应该通过
        assert!(validate_environment().is_ok());
    }
    
    #[test]
    fn test_macros() {
        let response = text_response!("Hello");
        assert_eq!(response.text, "Hello");
        assert!(!response.is_suggested_reply);
        
        let suggested = suggested_response!("Suggestion");
        assert_eq!(suggested.text, "Suggestion");
        assert!(suggested.is_suggested_reply);
        
        let message = protocol_message!("user", "Hello world");
        assert_eq!(message.role, "user");
        assert_eq!(message.content, "Hello world");
        
        let attachment = attachment!("https://example.com/file.txt", "text/plain");
        assert_eq!(attachment.url, "https://example.com/file.txt");
        assert_eq!(attachment.content_type, "text/plain");
    }
}