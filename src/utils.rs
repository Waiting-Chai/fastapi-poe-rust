//! 工具函数模块
//! 
//! 提供Poe协议相关的工具函数，包括标识符验证、请求验证、响应处理等辅助功能。

use regex::Regex;
use serde_json::Value;
use std::{
    collections::HashMap,
    sync::OnceLock,
    time::{SystemTime, UNIX_EPOCH},
};
use uuid::Uuid;

use crate::{
    error::{PoeError, PoeResult},
    types::{
        AttachmentUploadResponse, ConversationMessage, ErrorResponse, PartialResponse,
        ProtocolMessage, QueryRequest, ReportErrorRequest, ReportFeedbackRequest,
        SettingsRequest, SettingsResponse,
    },
};

/// 标识符验证正则表达式
static IDENTIFIER_REGEX: OnceLock<Regex> = OnceLock::new();

/// 获取标识符验证正则表达式
fn get_identifier_regex() -> &'static Regex {
    IDENTIFIER_REGEX.get_or_init(|| {
        Regex::new(r"^[a-zA-Z0-9_-]{1,32}$")
            .expect("Invalid identifier regex")
    })
}

/// 验证标识符
/// 
/// 根据Poe协议规范，标识符必须：
/// - 长度在1-32个字符之间
/// - 只包含字母、数字、下划线和连字符
/// 
/// # Arguments
/// 
/// * `identifier` - 要验证的标识符
/// 
/// # Returns
/// 
/// 如果标识符有效返回 `Ok(())`，否则返回错误
pub fn validate_identifier(identifier: &str) -> PoeResult<()> {
    if identifier.is_empty() {
        return Err(PoeError::validation("Identifier cannot be empty".to_string()));
    }

    if identifier.len() > 32 {
        return Err(PoeError::validation(format!("Identifier too long: {}", identifier)));
    }

    if !get_identifier_regex().is_match(identifier) {
        return Err(PoeError::validation(format!("Invalid identifier format: {}", identifier)));
    }

    Ok(())
}

/// 验证查询请求
pub fn validate_query_request(request: &QueryRequest) -> PoeResult<()> {
    // 验证查询内容长度
    if request.query.is_empty() {
        return Err(PoeError::invalid_request("Query cannot be empty"));
    }

    if request.query.len() > 100_000 {
        return Err(PoeError::invalid_request(
            "Query cannot be longer than 100,000 characters",
        ));
    }

    // 验证用户ID
    validate_identifier(&request.user_id)?;

    // 验证对话ID
    validate_identifier(&request.conversation_id)?;

    // 验证消息ID
    validate_identifier(&request.message_id)?;

    // 验证对话历史长度（如果存在）
    if let Some(ref conversation) = request.conversation {
        if conversation.len() > 100 {
            return Err(PoeError::invalid_request(
                "Conversation history cannot have more than 100 messages",
            ));
        }

        // 验证每条消息
        for message in conversation {
            validate_conversation_message(message)?;
        }
    }

    Ok(())
}

/// 验证对话消息
pub fn validate_conversation_message(message: &ConversationMessage) -> PoeResult<()> {
    // 验证消息内容长度
    if message.content.len() > 100_000 {
        return Err(PoeError::invalid_request(
            "Message content cannot be longer than 100,000 characters",
        ));
    }

    // 验证角色
    match message.role.as_str() {
        "system" | "user" | "assistant" => {},
        _ => return Err(PoeError::invalid_request(
            "Message role must be 'system', 'user', or 'assistant'",
        )),
    }

    // 验证消息ID（如果存在）
    if let Some(message_id) = &message.message_id {
        validate_identifier(message_id)?
    }

    Ok(())
}

/// 验证协议消息
pub fn validate_protocol_message(message: &ProtocolMessage) -> PoeResult<()> {
    // 验证消息内容长度
    if message.content.len() > 100_000 {
        return Err(PoeError::invalid_request(
            "Message content cannot be longer than 100,000 characters",
        ));
    }

    // 验证角色
    match message.role.as_str() {
        "system" | "user" | "bot" => {},
        _ => return Err(PoeError::invalid_request(
            "Message role must be 'system', 'user', or 'bot'",
        )),
    }

    // 验证消息ID（如果存在）
    if let Some(message_id) = &message.message_id {
        validate_identifier(message_id)?
    }

    // ProtocolMessage 不包含 attachments 字段，跳过附件验证

    Ok(())
}

/// 验证设置请求
pub fn validate_settings_request(_request: &SettingsRequest) -> PoeResult<()> {
    // SettingsRequest只有setting_type和parameters字段，不需要验证标识符
    Ok(())
}

/// 验证反馈报告请求
pub fn validate_report_feedback_request(request: &ReportFeedbackRequest) -> PoeResult<()> {
    validate_identifier(&request.message_id)?;
    
    // 验证反馈类型
    match request.feedback_type.as_str() {
        "like" | "dislike" => {},
        _ => return Err(PoeError::invalid_request(
            "Feedback type must be 'like' or 'dislike'",
        )),
    }

    Ok(())
}

/// 验证错误报告请求
pub fn validate_report_error_request(request: &ReportErrorRequest) -> PoeResult<()> {
    if let Some(message_id) = &request.message_id {
        validate_identifier(message_id)?;
    }
    
    if request.message.is_empty() {
        return Err(PoeError::invalid_request("Error message cannot be empty"));
    }

    if request.message.len() > 10_000 {
        return Err(PoeError::invalid_request(
            "Error message cannot be longer than 10,000 characters",
        ));
    }

    Ok(())
}

/// 验证响应大小
pub fn validate_response_size(content: &str) -> PoeResult<()> {
    if content.len() > 100_000 {
        return Err(PoeError::invalid_request(format!(
            "Response too large: {} bytes (max: 100000)",
            content.len()
        )));
    }
    Ok(())
}

/// 生成请求ID
pub fn generate_request_id() -> String {
    Uuid::new_v4().to_string()
}

/// 生成时间戳
pub fn generate_timestamp() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
}

/// 生成时间戳（毫秒）
pub fn generate_timestamp_millis() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis() as u64
}

/// 清理文本内容
pub fn sanitize_text(text: &str) -> String {
    text.chars()
        .filter(|c| !c.is_control() || *c == '\n' || *c == '\t')
        .collect()
}

/// 截断文本到指定长度
pub fn truncate_text(text: &str, max_length: usize) -> String {
    if text.len() <= max_length {
        text.to_string()
    } else {
        let mut truncated = text.chars().take(max_length - 3).collect::<String>();
        truncated.push_str("...");
        truncated
    }
}

/// 提取Bearer token
pub fn extract_bearer_token(authorization: &str) -> Option<&str> {
    authorization
        .strip_prefix("Bearer ")
        .or_else(|| authorization.strip_prefix("bearer "))
}

/// 验证用户代理
pub fn validate_user_agent(user_agent: &str, allowed_patterns: &[String]) -> bool {
    if allowed_patterns.is_empty() {
        return true;
    }

    for pattern in allowed_patterns {
        if pattern.contains('*') {
            // 简单的通配符匹配
            let regex_pattern = pattern.replace('*', ".*");
            if let Ok(regex) = Regex::new(&regex_pattern) {
                if regex.is_match(user_agent) {
                    return true;
                }
            }
        } else if user_agent == pattern {
            return true;
        }
    }

    false
}

/// 创建错误响应
pub fn create_error_response(error: &PoeError) -> ErrorResponse {
    ErrorResponse {
        error_code: error.error_code().to_string(),
        error_message: error.to_string(),
        details: None,
    }
}

/// 创建部分响应
pub fn create_partial_response(text: String, is_suggested_reply: bool) -> PartialResponse {
    PartialResponse {
        text,
        is_suggested_reply,
        is_replace_response: false,
    }
}

/// 创建设置响应
pub fn create_settings_response(
    server_bot_dependencies: HashMap<String, u32>,
    allow_attachments: bool,
    introduction_message: Option<String>,
) -> SettingsResponse {
    SettingsResponse {
        server_bot_dependencies,
        allow_attachments,
        introduction_message,
        expand_text_attachments: true,
        enable_image_comprehension: false,
        enforce_author_role_alternation: false,
        enable_multi_bot_chat_prompting: false,
    }
}

/// 解析JSON值为指定类型
pub fn parse_json_value<T>(value: &Value) -> PoeResult<T>
where
    T: serde::de::DeserializeOwned,
{
    serde_json::from_value(value.clone())
        .map_err(|e| PoeError::invalid_request(format!("Failed to parse JSON: {}", e)))
}

/// 将结构体转换为JSON值
pub fn to_json_value<T>(value: &T) -> PoeResult<Value>
where
    T: serde::Serialize,
{
    serde_json::to_value(value)
        .map_err(|e| PoeError::internal(format!("Failed to serialize to JSON: {}", e)))
}

/// 合并JSON对象
pub fn merge_json_objects(base: &mut Value, overlay: &Value) {
    if let (Value::Object(base_map), Value::Object(overlay_map)) = (base, overlay) {
        for (key, value) in overlay_map {
            match base_map.get_mut(key) {
                Some(base_value) if base_value.is_object() && value.is_object() => {
                    merge_json_objects(base_value, value);
                }
                _ => {
                    base_map.insert(key.clone(), value.clone());
                }
            }
        }
    }
}

/// 计算字符串的字节大小
pub fn calculate_byte_size(text: &str) -> usize {
    text.len()
}

/// 验证URL格式
pub fn validate_url(url: &str) -> PoeResult<()> {
    if url.is_empty() {
        return Err(PoeError::invalid_request("URL cannot be empty"));
    }

    if !url.starts_with("http://") && !url.starts_with("https://") {
        return Err(PoeError::invalid_request("URL must start with http:// or https://"));
    }

    if url.len() > 2048 {
        return Err(PoeError::invalid_request("URL cannot be longer than 2048 characters"));
    }

    Ok(())
}

/// 验证内容类型
pub fn validate_content_type(content_type: &str) -> PoeResult<()> {
    if content_type.is_empty() {
        return Err(PoeError::invalid_request("Content type cannot be empty"));
    }

    // 基本的MIME类型验证
    if !content_type.contains('/') {
        return Err(PoeError::invalid_request("Invalid content type format"));
    }

    let parts: Vec<&str> = content_type.split('/').collect();
    if parts.len() != 2 || parts[0].is_empty() || parts[1].is_empty() {
        return Err(PoeError::invalid_request("Invalid content type format"));
    }

    Ok(())
}

/// 创建附件上传响应
pub fn create_attachment_upload_response(
    download_url: String,
    inline_ref: Option<String>,
) -> AttachmentUploadResponse {
    AttachmentUploadResponse {
        download_url,
        inline_ref,
    }
}

/// 格式化错误消息
pub fn format_error_message(error: &PoeError, include_details: bool) -> String {
    if include_details {
        format!("{}: {}", error.error_code(), error)
    } else {
        error.to_string()
    }
}

/// 检查是否为流式请求
pub fn is_streaming_request(headers: &HashMap<String, String>) -> bool {
    headers
        .get("accept")
        .map(|accept| accept.contains("text/event-stream"))
        .unwrap_or(false)
}

/// 创建服务器发送事件格式的数据
pub fn create_sse_data(event_type: &str, data: &str) -> String {
    format!("event: {}\ndata: {}\n\n", event_type, data)
}

/// 创建流式响应块
pub fn create_stream_chunk(text: &str, is_final: bool) -> PoeResult<String> {
    let partial_response = PartialResponse {
        text: text.to_string(),
        is_suggested_reply: false,
        is_replace_response: false,
    };

    let json_data = serde_json::to_string(&partial_response)
        .map_err(|e| PoeError::internal(format!("Failed to serialize stream chunk: {}", e)))?;

    let event_type = if is_final { "done" } else { "text" };
    Ok(create_sse_data(event_type, &json_data))
}

/// 验证流式响应块大小
pub fn validate_stream_chunk_size(chunk: &str, max_size: usize) -> PoeResult<()> {
    if chunk.len() > max_size {
        return Err(PoeError::invalid_request(format!(
            "Stream chunk size ({} bytes) exceeds maximum allowed size ({} bytes)",
            chunk.len(),
            max_size
        )));
    }
    Ok(())
}

/// 工具函数的测试模块
#[cfg(test)]
mod tests {
    use super::*;
    #[allow(unused_imports)]
    use crate::types::{Attachment, ConversationContext};

    #[test]
    fn test_validate_identifier() {
        // 有效标识符
        assert!(validate_identifier("valid_id").is_ok());
        assert!(validate_identifier("valid-id").is_ok());
        assert!(validate_identifier("ValidId123").is_ok());
        assert!(validate_identifier("a").is_ok());
        assert!(validate_identifier("12345").is_ok());

        // 无效标识符
        assert!(validate_identifier("").is_err());
        assert!(validate_identifier("invalid id").is_err()); // 包含空格
        assert!(validate_identifier("invalid@id").is_err()); // 包含特殊字符
        assert!(validate_identifier(&"a".repeat(33)).is_err()); // 超过32字符
    }

    #[test]
    fn test_validate_protocol_message() {
        let valid_message = ProtocolMessage {
            role: "user".to_string(),
            content: "Hello, world!".to_string(),
            message_id: Some("msg_123".to_string()),
            parent_message_id: None,
            attachments: vec![],
            metadata: HashMap::new(),
            timestamp: None,
        };
        assert!(validate_protocol_message(&valid_message).is_ok());

        let invalid_role_message = ProtocolMessage {
            role: "invalid".to_string(),
            content: "Hello, world!".to_string(),
            message_id: None,
            parent_message_id: None,
            attachments: vec![],
            metadata: HashMap::new(),
            timestamp: None,
        };
        assert!(validate_protocol_message(&invalid_role_message).is_err());

        let too_long_message = ProtocolMessage {
            role: "user".to_string(),
            content: "a".repeat(100_001),
            message_id: None,
            parent_message_id: None,
            attachments: vec![],
            metadata: HashMap::new(),
            timestamp: None,
        };
        assert!(validate_protocol_message(&too_long_message).is_err());
    }

    #[test]
    fn test_extract_bearer_token() {
        assert_eq!(extract_bearer_token("Bearer token123"), Some("token123"));
        assert_eq!(extract_bearer_token("bearer token123"), Some("token123"));
        assert_eq!(extract_bearer_token("Basic token123"), None);
        assert_eq!(extract_bearer_token("token123"), None);
    }

    #[test]
    fn test_validate_user_agent() {
        let patterns = vec![
            "Poe-Server-Bot-*".to_string(),
            "exact-match".to_string(),
        ];

        assert!(validate_user_agent("Poe-Server-Bot-1.0", &patterns));
        assert!(validate_user_agent("exact-match", &patterns));
        assert!(!validate_user_agent("other-agent", &patterns));
        assert!(validate_user_agent("any-agent", &[])); // 空模式允许所有
    }

    #[test]
    fn test_truncate_text() {
        assert_eq!(truncate_text("hello", 10), "hello");
        assert_eq!(truncate_text("hello world", 8), "hello...");
        assert_eq!(truncate_text("hi", 5), "hi");
    }

    #[test]
    fn test_sanitize_text() {
        let input = "Hello\x00World\nTest\tTab";
        let output = sanitize_text(input);
        assert_eq!(output, "HelloWorld\nTest\tTab");
    }

    #[test]
    fn test_validate_url() {
        assert!(validate_url("https://example.com").is_ok());
        assert!(validate_url("http://example.com").is_ok());
        assert!(validate_url("").is_err());
        assert!(validate_url("ftp://example.com").is_err());
        assert!(validate_url(&format!("https://example.com/{}", "a".repeat(2048))).is_err());
    }

    #[test]
    fn test_validate_content_type() {
        assert!(validate_content_type("text/plain").is_ok());
        assert!(validate_content_type("application/json").is_ok());
        assert!(validate_content_type("image/png").is_ok());
        assert!(validate_content_type("").is_err());
        assert!(validate_content_type("invalid").is_err());
        assert!(validate_content_type("text/").is_err());
        assert!(validate_content_type("/plain").is_err());
    }

    #[test]
    fn test_generate_request_id() {
        let id1 = generate_request_id();
        let id2 = generate_request_id();
        assert_ne!(id1, id2);
        assert!(Uuid::parse_str(&id1).is_ok());
        assert!(Uuid::parse_str(&id2).is_ok());
    }

    #[test]
    fn test_create_sse_data() {
        let sse_data = create_sse_data("text", "{\"message\": \"hello\"}");
        assert_eq!(sse_data, "event: text\ndata: {\"message\": \"hello\"}\n\n");
    }

    #[test]
    fn test_is_streaming_request() {
        let mut headers = HashMap::new();
        headers.insert("accept".to_string(), "text/event-stream".to_string());
        assert!(is_streaming_request(&headers));

        headers.insert("accept".to_string(), "application/json".to_string());
        assert!(!is_streaming_request(&headers));

        let empty_headers = HashMap::new();
        assert!(!is_streaming_request(&empty_headers));
    }

    #[test]
    fn test_merge_json_objects() {
        let mut base = serde_json::json!({
            "a": 1,
            "b": {
                "c": 2
            }
        });

        let overlay = serde_json::json!({
            "b": {
                "d": 3
            },
            "e": 4
        });

        merge_json_objects(&mut base, &overlay);

        let expected = serde_json::json!({
            "a": 1,
            "b": {
                "c": 2,
                "d": 3
            },
            "e": 4
        });

        assert_eq!(base, expected);
    }
}