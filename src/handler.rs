//! 请求处理器模块
//! 
//! 实现Poe协议中各种请求类型的处理逻辑，包括query、settings、report_feedback等。
//! 提供异步处理和流式响应支持。

use axum::{
    extract::{Request, State},
    http::HeaderMap,
    response::{IntoResponse, Response, Sse},
    Json,
};
use async_trait::async_trait;
use futures::stream::{self, Stream};
use futures::StreamExt;
use serde_json::{json, Value};
use std::{
    collections::HashMap,
    convert::Infallible,
    sync::Arc,
    time::{Duration, SystemTime, UNIX_EPOCH},
};
use tokio::time::sleep;
use tracing::{debug, info, warn};

use crate::{
    auth::{get_auth_info_from_headers, AuthInfo},
    error::{PoeError, PoeResult},
    types::*,
};

/// 请求处理器配置
#[derive(Debug, Clone)]
pub struct HandlerConfig {
    /// 最大响应长度（字符数）
    pub max_response_length: usize,
    /// 请求超时时间（秒）
    pub request_timeout: u64,
    /// 最大事件数量
    pub max_events: usize,
    /// 是否启用流式响应
    pub enable_streaming: bool,
    /// 流式响应间隔（毫秒）
    pub streaming_interval_ms: u64,
    /// 机器人名称
    pub bot_name: String,
    /// 机器人描述
    pub bot_description: Option<String>,
    /// 处理器名称
    pub name: String,
    /// 处理器描述
    pub description: String,
}

impl Default for HandlerConfig {
    fn default() -> Self {
        Self {
            max_response_length: 100_000,
            request_timeout: 600,
            max_events: 1000,
            enable_streaming: true,
            streaming_interval_ms: 100,
            bot_name: "Poe Bot".to_string(),
            bot_description: None,
            name: "Default Handler".to_string(),
            description: "Default Poe bot handler".to_string(),
        }
    }
}

/// 请求处理器状态
#[derive(Debug, Clone)]
pub struct HandlerState {
    /// 处理器配置
    pub config: HandlerConfig,
    /// 机器人处理器实例
    pub bot_handler: Arc<dyn BotHandler + Send + Sync>,
}

/// 机器人处理器trait
/// 
/// 用户需要实现此trait来定义机器人的具体行为
#[async_trait]
pub trait BotHandler: std::fmt::Debug {
    /// 处理查询请求
    async fn handle_query(&self, request: &QueryRequest) -> PoeResult<PoeResponse>;
    
    /// 处理设置请求
    async fn handle_settings(&self) -> PoeResult<SettingsResponse> {
        Ok(SettingsResponse::default())
    }
    
    /// 处理反馈报告
    async fn handle_report_feedback(&self, request: &ReportFeedbackRequest) -> PoeResult<()> {
        debug!("Received feedback report: {:?}", request);
        Ok(())
    }
    
    /// 处理错误报告
    async fn handle_report_error(&self, request: &ReportErrorRequest) -> PoeResult<()> {
        warn!("Received error report: {:?}", request);
        Ok(())
    }
}

/// 默认机器人处理器实现
#[derive(Debug)]
pub struct DefaultBotHandler {
    /// Handler name
    pub name: String,
    /// Handler description
    pub description: String,
}

impl DefaultBotHandler {
    /// 创建新的默认机器人处理器
    pub fn new<S: Into<String>>(name: S, description: S) -> Self {
        Self {
            name: name.into(),
            description: description.into(),
        }
    }
}

impl HandlerConfig {
    /// 创建新的处理器配置
    pub fn new<S: Into<String>>(name: S, description: S) -> Self {
        Self {
            max_response_length: 100_000,
            request_timeout: 600,
            max_events: 1000,
            enable_streaming: true,
            streaming_interval_ms: 100,
            bot_name: "Poe Bot".to_string(),
            bot_description: None,
            name: name.into(),
            description: description.into(),
        }
    }
}

#[async_trait]
impl BotHandler for DefaultBotHandler {
    async fn handle_query(&self, request: &QueryRequest) -> PoeResult<PoeResponse> {
        let response_text = format!("Hello! I'm {}. You said: {}", self.name, request.query);
        
        Ok(PoeResponse::text(response_text))
    }
    
    async fn handle_settings(&self) -> PoeResult<SettingsResponse> {
        Ok(SettingsResponse {
            server_bot_dependencies: HashMap::new(),
            allow_attachments: false,
            introduction_message: Some(format!(
                "Hello! I'm {}. {}", 
                self.name, 
                self.description
            )),
            expand_text_attachments: true,
            enable_image_comprehension: false,
            enforce_author_role_alternation: true,
            enable_multi_bot_chat_prompting: false,
        })
    }
}

/// 主要的请求处理函数
pub async fn handle_poe_request(
    State(handler_state): State<HandlerState>,
    headers: HeaderMap,
    request: Request,
) -> Result<Response, PoeError> {
    // 先从headers中获取认证信息
    let auth_info = get_auth_info_from_headers(&headers)
        .ok_or_else(|| PoeError::authentication("Missing authentication info"))?;
    
    debug!("Processing Poe request from authenticated user");
    
    // 提取请求体
    let body_bytes = axum::body::to_bytes(request.into_body(), usize::MAX)
        .await
        .map_err(|e| PoeError::invalid_request(format!("Failed to read request body: {}", e)))?;
    
    // 解析请求类型
    let request_value: Value = serde_json::from_slice(&body_bytes)
        .map_err(|e| PoeError::invalid_request(format!("Invalid JSON: {}", e)))?;
    
    let request_type = request_value.get("type")
        .and_then(|t| t.as_str())
        .ok_or_else(|| PoeError::invalid_request("Missing request type"))?;
    
    info!("Handling request type: {}", request_type);
    
    // 根据请求类型分发处理
    match request_type {
        "query" => handle_query_request(handler_state, request_value, &auth_info).await,
        "settings" => handle_settings_request(handler_state, &auth_info).await,
        "report_feedback" => handle_report_feedback_request(handler_state, request_value, &auth_info).await,
        "report_error" => handle_report_error_request(handler_state, request_value, &auth_info).await,
        _ => Err(PoeError::unsupported_request_type(request_type)),
    }
}

/// 处理查询请求
async fn handle_query_request(
    handler_state: HandlerState,
    request_value: Value,
    _auth_info: &AuthInfo,
) -> Result<Response, PoeError> {
    let query_request: QueryRequest = serde_json::from_value(request_value)
        .map_err(|e| PoeError::invalid_request(format!("Invalid query request: {}", e)))?;
    
    // 验证请求
    validate_query_request(&query_request, &handler_state.config)?;
    
    // 处理请求
    if handler_state.config.enable_streaming {
        handle_streaming_query(handler_state, query_request).await
    } else {
        handle_non_streaming_query(handler_state, query_request).await
    }
}

/// 处理非流式查询
async fn handle_non_streaming_query(
    handler_state: HandlerState,
    query_request: QueryRequest,
) -> Result<Response, PoeError> {
    let response = handler_state.bot_handler.handle_query(&query_request).await?;
    
    // 验证响应
    validate_query_response(&response, &handler_state.config)?;
    
    Ok(Json(response).into_response())
}

/// 处理流式查询
async fn handle_streaming_query(
    handler_state: HandlerState,
    query_request: QueryRequest,
) -> Result<Response, PoeError> {
    let response = handler_state.bot_handler.handle_query(&query_request).await?;
    
    // 验证响应
    validate_query_response(&response, &handler_state.config)?;
    
    // 创建流式响应
    let stream = create_streaming_response(response, handler_state.config.streaming_interval_ms);
    
    Ok(Sse::new(stream)
        .keep_alive(
            axum::response::sse::KeepAlive::new()
                .interval(Duration::from_millis(handler_state.config.streaming_interval_ms))
                .text("keep-alive")
        )
        .into_response())
}

/// 创建流式响应
fn create_streaming_response(
    response: PoeResponse,
    interval_ms: u64,
) -> impl Stream<Item = Result<axum::response::sse::Event, Infallible>> {
    let events = response.events;
    
    stream::iter(events.into_iter().enumerate())
        .then(move |(index, event)| async move {
            if index > 0 {
                sleep(Duration::from_millis(interval_ms)).await;
            }
            
            let event_data = json!({
                "text": event.text.unwrap_or_default(),
                "event_type": event.event_type
            });
            
            Ok(axum::response::sse::Event::default()
                .event("partial_response")
                .data(event_data.to_string()))
        })
}

/// 处理设置请求
async fn handle_settings_request(
    handler_state: HandlerState,
    _auth_info: &AuthInfo,
) -> Result<Response, PoeError> {
    let settings = handler_state.bot_handler.handle_settings().await?;
    Ok(Json(settings).into_response())
}

/// 处理反馈报告请求
async fn handle_report_feedback_request(
    handler_state: HandlerState,
    request_value: Value,
    _auth_info: &AuthInfo,
) -> Result<Response, PoeError> {
    let feedback_request: ReportFeedbackRequest = serde_json::from_value(request_value)
        .map_err(|e| PoeError::invalid_request(format!("Invalid feedback request: {}", e)))?;
    
    handler_state.bot_handler.handle_report_feedback(&feedback_request).await?;
    
    Ok(Json(json!({"status": "ok"})).into_response())
}

/// 处理错误报告请求
async fn handle_report_error_request(
    handler_state: HandlerState,
    request_value: Value,
    _auth_info: &AuthInfo,
) -> Result<Response, PoeError> {
    let error_request: ReportErrorRequest = serde_json::from_value(request_value)
        .map_err(|e| PoeError::invalid_request(format!("Invalid error request: {}", e)))?;
    
    handler_state.bot_handler.handle_report_error(&error_request).await?;
    
    Ok(Json(json!({"status": "ok"})).into_response())
}

/// 验证查询请求
fn validate_query_request(
    request: &QueryRequest,
    config: &HandlerConfig,
) -> PoeResult<()> {
    // 检查查询内容
    if request.query.is_empty() {
        return Err(PoeError::invalid_request("Query cannot be empty"));
    }
    
    // 检查查询内容长度
    if request.query.len() > config.max_response_length {
        return Err(PoeError::invalid_request(format!(
            "Query too long: {} characters (max: {})",
            request.query.len(), config.max_response_length
        )));
    }
    
    // 检查对话历史消息数量
    if let Some(ref conversation) = request.conversation {
        if conversation.len() > config.max_events {
            return Err(PoeError::invalid_request(format!(
                "Too many conversation messages: {} (max: {})",
                conversation.len(), config.max_events
            )));
        }
    }
    
    // 验证用户ID格式
    if crate::utils::validate_identifier(&request.user_id).is_err() {
        return Err(PoeError::validation(format!("Invalid user ID: {}", &request.user_id)));
    }
    
    // 验证对话ID格式
    if crate::utils::validate_identifier(&request.conversation_id).is_err() {
        return Err(PoeError::validation(format!("Invalid conversation ID: {}", &request.conversation_id)));
    }
    
    Ok(())
}

/// 验证查询响应
fn validate_query_response(
    response: &PoeResponse,
    config: &HandlerConfig,
) -> PoeResult<()> {
    // 检查事件数量
    if response.events.len() > config.max_events {
        return Err(PoeError::invalid_request(format!(
            "Too many response events: {} (max: {})",
            response.events.len(), config.max_events
        )));
    }
    
    // 检查响应总长度
    let total_length: usize = response.events.iter()
        .map(|event| event.text.as_ref().map_or(0, |t| t.len()))
        .sum();
    
    if total_length > config.max_response_length {
        return Err(PoeError::invalid_request(format!(
            "Response too long: {} characters (max: {})",
            total_length, config.max_response_length
        )));
    }
    
    Ok(())
}

/// 健康检查处理器
pub async fn health_check() -> impl IntoResponse {
    let timestamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs();
    
    Json(json!({
        "status": "healthy",
        "timestamp": timestamp,
        "version": env!("CARGO_PKG_VERSION")
    }))
}

/// 根路径处理器（返回机器人信息）
pub async fn root_handler(
    State(handler_state): State<HandlerState>,
) -> impl IntoResponse {
    Json(json!({
        "bot_name": handler_state.config.bot_name,
        "description": handler_state.config.bot_description,
        "version": env!("CARGO_PKG_VERSION"),
        "poe_protocol_version": "1.0",
        "capabilities": {
            "streaming": handler_state.config.enable_streaming,
            "max_response_length": handler_state.config.max_response_length,
            "max_events": handler_state.config.max_events
        }
    }))
}

/// 处理CORS预检请求
pub async fn handle_cors_preflight() -> impl IntoResponse {
    crate::auth::utils::create_cors_preflight_response()
}

/// 请求处理工具函数
pub mod utils {
    use super::*;
    
    /// 提取请求元数据
    pub fn extract_request_metadata(headers: &HeaderMap) -> HashMap<String, String> {
        let mut metadata = HashMap::new();
        
        if let Some(user_agent) = headers.get("user-agent").and_then(|h| h.to_str().ok()) {
            metadata.insert("user_agent".to_string(), user_agent.to_string());
        }
        
        if let Some(content_type) = headers.get("content-type").and_then(|h| h.to_str().ok()) {
            metadata.insert("content_type".to_string(), content_type.to_string());
        }
        
        if let Some(accept) = headers.get("accept").and_then(|h| h.to_str().ok()) {
            metadata.insert("accept".to_string(), accept.to_string());
        }
        
        metadata
    }
    
    /// 记录请求信息
    pub fn log_request_info(
        request_type: &str,
        auth_info: &AuthInfo,
        metadata: &HashMap<String, String>,
    ) {
        info!(
            request_type = request_type,
            user_agent = metadata.get("user_agent").unwrap_or(&"unknown".to_string()),
            remote_addr = auth_info.remote_addr.as_deref().unwrap_or("unknown"),
            "Processing request"
        );
    }
    
    /// 创建错误响应
    pub fn create_error_response(error: PoeError) -> Response {
        error.into_response()
    }
    
    /// 验证请求大小
    pub fn validate_request_size(size: usize, max_size: usize) -> PoeResult<()> {
        if size > max_size {
            Err(PoeError::invalid_request(format!(
                "Request too large: {} bytes (max: {})",
                size, max_size
            )))
        } else {
            Ok(())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    // Test imports are intentionally unused in some test cases
    #[allow(unused_imports)]
    use crate::types::*;
    
    #[tokio::test]
    async fn test_default_bot_handler() {
        let handler = DefaultBotHandler::new("Test Bot", "A test bot");
        
        let request = QueryRequest {
            query: "Hello".to_string(),
            user_id: "user_123".to_string(),
            conversation_id: "conv_456".to_string(),
            message_id: "msg_1".to_string(),
            language_code: None,
            metadata: None,
            conversation: None,
        };
        
        let response = handler.handle_query(&request).await.unwrap();
        assert!(!response.events.is_empty());
        assert!(response.events[0].text.as_ref().unwrap().contains("Test Bot"));
    }
    
    #[test]
    fn test_validate_query_request() {
        let config = HandlerConfig::default();
        
        let valid_request = QueryRequest {
            query: "Hello".to_string(),
            user_id: "user_123".to_string(),
            conversation_id: "conv_456".to_string(),
            message_id: "msg_1".to_string(),
            language_code: None,
            metadata: None,
            conversation: None,
        };
        
        assert!(validate_query_request(&valid_request, &config).is_ok());
        
        // 测试空查询
        let empty_request = QueryRequest {
            query: "".to_string(),
            user_id: "user_123".to_string(),
            conversation_id: "conv_456".to_string(),
            message_id: "msg_1".to_string(),
            language_code: None,
            metadata: None,
            conversation: None,
        };
        
        assert!(validate_query_request(&empty_request, &config).is_err());
    }
}