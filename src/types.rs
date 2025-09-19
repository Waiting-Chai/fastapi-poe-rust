//! 核心数据类型定义
//! 
//! 本模块定义了与Poe协议交互所需的所有数据结构，包括请求、响应、事件类型等。
//! 严格遵循Poe协议规范 v1.0 的要求。

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Poe协议请求结构
/// 
/// 这是从Poe服务器接收到的主要请求结构，包含所有可能的请求类型。
#[derive(Debug, Clone, Deserialize)]
pub struct PoeRequest {
    /// API版本号，如 "1.0"
    pub version: String,
    
    /// 请求类型
    #[serde(rename = "type")]
    pub request_type: RequestType,
    
    /// 查询请求内容（当type为query时存在）
    pub query: Option<QueryRequest>,
    
    /// 用户标识符
    pub user_id: Option<String>,
    
    /// 对话标识符
    pub conversation_id: Option<String>,
    
    /// 消息标识符
    pub message_id: Option<String>,
    
    /// 反馈相关数据（用于report_feedback和report_reaction）
    pub feedback: Option<FeedbackData>,
    
    /// 错误报告数据（用于report_error）
    pub error: Option<ErrorReport>,
}

/// 请求类型枚举
/// 
/// 定义了Poe协议支持的所有请求类型。
#[derive(Debug, Clone, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum RequestType {
    /// 用户查询请求
    Query,
    /// 设置查询请求
    Settings,
    /// 反馈报告（已弃用，推荐使用report_reaction）
    ReportFeedback,
    /// 反应报告
    ReportReaction,
    /// 错误报告
    ReportError,
}

/// 查询请求结构
/// 
/// 包含用户发送的查询内容和相关元数据。
#[derive(Debug, Clone, Deserialize)]
pub struct QueryRequest {
    /// 用户查询文本
    pub query: String,
    
    /// 用户标识符
    pub user_id: String,
    
    /// 对话标识符
    pub conversation_id: String,
    
    /// 消息标识符
    pub message_id: String,
    
    /// 语言代码（可选）
    pub language_code: Option<String>,
    
    /// 附加元数据
    pub metadata: Option<serde_json::Value>,
    
    /// 对话历史消息
    pub conversation: Option<Vec<ConversationMessage>>,
}

/// 对话消息结构
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct ConversationMessage {
    /// 消息角色（user/assistant/system）
    pub role: String,
    
    /// 消息内容
    pub content: String,
    
    /// 消息ID
    pub message_id: Option<String>,
    
    /// 创建时间戳
    pub timestamp: Option<u64>,
}

/// 反馈数据结构
#[derive(Debug, Clone, Deserialize)]
pub struct FeedbackData {
    /// 反馈类型（like/dislike等）
    pub feedback_type: String,
    
    /// 相关消息ID
    pub message_id: String,
    
    /// 反馈内容
    pub content: Option<String>,
}

/// 错误报告结构
#[derive(Debug, Clone, Deserialize)]
pub struct ErrorReport {
    /// 错误类型
    pub error_type: String,
    
    /// 错误消息
    pub message: String,
    
    /// 错误详情
    pub details: Option<serde_json::Value>,
}

/// Poe协议响应结构
/// 
/// 这是发送给Poe服务器的响应结构。
#[derive(Debug, Clone, Serialize)]
pub struct PoeResponse {
    /// 响应事件列表
    pub events: Vec<ResponseEvent>,
    
    /// 是否为建议回复
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_suggested_reply: Option<bool>,
    
    /// 内容类型
    #[serde(skip_serializing_if = "Option::is_none")]
    pub content_type: Option<ContentType>,
}

/// 响应事件结构
/// 
/// 表示响应中的单个事件，可以是文本、替换响应等。
#[derive(Debug, Clone, Serialize)]
pub struct ResponseEvent {
    /// 事件类型
    pub event_type: EventType,
    
    /// 文本内容（用于text事件）
    #[serde(skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
    
    /// 事件数据（用于其他类型事件）
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<serde_json::Value>,
}

/// 事件类型枚举
/// 
/// 定义了响应中支持的所有事件类型。
#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum EventType {
    /// 文本事件
    Text,
    /// 替换响应事件
    ReplaceResponse,
    /// 建议回复事件
    SuggestedReply,
    /// 元数据事件
    Meta,
    /// 错误事件
    Error,
}

/// 内容类型枚举
/// 
/// 定义了支持的内容类型。
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[derive(Default)]
pub enum ContentType {
    /// 纯文本
    #[serde(rename = "text/plain")]
    #[default]
    TextPlain,
    /// Markdown文本
    #[serde(rename = "text/markdown")]
    TextMarkdown,
}


/// 机器人设置结构
/// 
/// 用于响应settings请求的机器人配置信息。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BotSettings {
    /// 机器人名称
    pub name: String,
    
    /// 机器人描述
    pub description: Option<String>,
    
    /// 支持的功能列表
    pub capabilities: Vec<String>,
    
    /// 默认内容类型
    pub default_content_type: ContentType,
    
    /// 是否支持流式响应
    pub supports_streaming: bool,
    
    /// 最大响应长度
    pub max_response_length: Option<usize>,
    
    /// 其他设置
    pub settings: Option<HashMap<String, serde_json::Value>>,
}

impl Default for BotSettings {
    fn default() -> Self {
        Self {
            name: "Poe Bot".to_string(),
            description: None,
            capabilities: vec!["text_generation".to_string()],
            default_content_type: ContentType::TextPlain,
            supports_streaming: true,
            max_response_length: Some(512_000),
            settings: None,
        }
    }
}

/// 设置响应结构
#[derive(Debug, Clone, Serialize)]
pub struct SettingsResponse {
    /// 服务器机器人依赖
    pub server_bot_dependencies: HashMap<String, u32>,
    
    /// 是否允许附件
    pub allow_attachments: bool,
    
    /// 介绍消息
    pub introduction_message: Option<String>,
    
    /// 是否展开文本附件
    pub expand_text_attachments: bool,
    
    /// 是否启用图像理解
    pub enable_image_comprehension: bool,
    
    /// 是否强制作者角色交替
    pub enforce_author_role_alternation: bool,
    
    /// 是否启用多机器人聊天提示
    pub enable_multi_bot_chat_prompting: bool,
}

impl Default for SettingsResponse {
    fn default() -> Self {
        Self {
            server_bot_dependencies: HashMap::new(),
            allow_attachments: false,
            introduction_message: None,
            expand_text_attachments: true,
            enable_image_comprehension: false,
            enforce_author_role_alternation: true,
            enable_multi_bot_chat_prompting: false,
        }
    }
}

/// 健康检查响应结构
#[derive(Debug, Clone, Serialize)]
pub struct HealthResponse {
    /// 服务状态
    pub status: String,
    
    /// SDK版本
    pub version: String,
    
    /// 服务运行时间（秒）
    pub uptime: u64,
    
    /// 额外信息
    pub info: Option<HashMap<String, serde_json::Value>>,
}

/// 流式响应事件
/// 
/// 用于服务器发送事件(SSE)的流式响应。
#[derive(Debug, Clone, Serialize)]
pub struct StreamEvent {
    /// 事件ID
    pub id: Option<String>,
    
    /// 事件类型
    pub event: Option<String>,
    
    /// 事件数据
    pub data: String,
}

/// 附件结构
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Attachment {
    /// 附件URL
    pub url: String,
    
    /// 内容类型
    pub content_type: String,
    
    /// 附件名称（可选）
    pub name: Option<String>,
}

impl Attachment {
    /// 创建新的附件
    pub fn new(url: String, content_type: String) -> Self {
        Self {
            url,
            content_type,
            name: None,
        }
    }
    
    /// 创建带名称的附件
    pub fn with_name(url: String, content_type: String, name: String) -> Self {
        Self {
            url,
            content_type,
            name: Some(name),
        }
    }
}

/// 协议消息结构（用于内部处理）
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProtocolMessage {
    /// 消息内容
    pub content: String,
    
    /// 消息角色
    pub role: String,
    
    /// 消息ID
    pub message_id: Option<String>,
    
    /// 父消息ID
    pub parent_message_id: Option<String>,
    
    /// 附件列表
    pub attachments: Vec<Attachment>,
    
    /// 元数据
    pub metadata: HashMap<String, serde_json::Value>,
    
    /// 时间戳
    pub timestamp: Option<u64>,
}

/// 附件上传响应
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AttachmentUploadResponse {
    /// 下载URL
    pub download_url: String,
    
    /// 内联引用
    pub inline_ref: Option<String>,
}

/// 对话上下文
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConversationContext {
    /// 对话ID
    pub conversation_id: String,
    
    /// 用户ID
    pub user_id: String,
    
    /// 消息历史
    pub messages: Vec<ConversationMessage>,
    
    /// 上下文元数据
    pub metadata: Option<HashMap<String, serde_json::Value>>,
}

/// 错误响应结构
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ErrorResponse {
    /// 错误代码
    pub error_code: String,
    
    /// 错误消息
    pub error_message: String,
    
    /// 错误详情
    pub details: Option<serde_json::Value>,
}

/// 部分响应结构（用于流式响应）
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PartialResponse {
    /// 部分文本内容
    pub text: String,
    
    /// 是否为建议回复
    pub is_suggested_reply: bool,
    
    /// 是否为替换响应
    pub is_replace_response: bool,
}

impl PartialResponse {
    /// 创建普通文本响应
    pub fn new<S: Into<String>>(text: S) -> Self {
        Self {
            text: text.into(),
            is_suggested_reply: false,
            is_replace_response: false,
        }
    }
    
    /// 创建建议回复响应
    pub fn new_suggested<S: Into<String>>(text: S) -> Self {
        Self {
            text: text.into(),
            is_suggested_reply: true,
            is_replace_response: false,
        }
    }
    
    /// 创建替换响应
    pub fn new_replace<S: Into<String>>(text: S) -> Self {
        Self {
            text: text.into(),
            is_suggested_reply: false,
            is_replace_response: true,
        }
    }
}

/// 错误报告请求
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReportErrorRequest {
    /// 错误类型
    pub error_type: String,
    
    /// 错误消息
    pub message: String,
    
    /// 相关消息ID
    pub message_id: Option<String>,
    
    /// 错误详情
    pub details: Option<serde_json::Value>,
}

/// 反馈报告请求
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReportFeedbackRequest {
    /// 反馈类型
    pub feedback_type: String,
    
    /// 相关消息ID
    pub message_id: String,
    
    /// 反馈内容
    pub content: Option<String>,
    
    /// 反馈评分
    pub rating: Option<i32>,
}

/// 设置请求结构
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SettingsRequest {
    /// 请求的设置类型
    pub setting_type: Option<String>,
    
    /// 请求参数
    pub parameters: Option<HashMap<String, serde_json::Value>>,
}

/// 便利构造函数实现
impl ResponseEvent {
    /// 创建文本事件
    pub fn text<S: Into<String>>(text: S) -> Self {
        Self {
            event_type: EventType::Text,
            text: Some(text.into()),
            data: None,
        }
    }
    
    /// 创建替换响应事件
    pub fn replace_response<S: Into<String>>(text: S) -> Self {
        Self {
            event_type: EventType::ReplaceResponse,
            text: Some(text.into()),
            data: None,
        }
    }
    
    /// 创建建议回复事件
    pub fn suggested_reply<S: Into<String>>(text: S) -> Self {
        Self {
            event_type: EventType::SuggestedReply,
            text: Some(text.into()),
            data: None,
        }
    }
    
    /// 创建元数据事件
    pub fn meta(data: serde_json::Value) -> Self {
        Self {
            event_type: EventType::Meta,
            text: None,
            data: Some(data),
        }
    }
    
    /// 创建错误事件
    pub fn error<S: Into<String>>(message: S) -> Self {
        Self {
            event_type: EventType::Error,
            text: Some(message.into()),
            data: None,
        }
    }
}

impl PoeResponse {
    /// 创建简单文本响应
    pub fn text<S: Into<String>>(text: S) -> Self {
        Self {
            events: vec![ResponseEvent::text(text)],
            is_suggested_reply: None,
            content_type: Some(ContentType::TextPlain),
        }
    }
    
    /// 创建Markdown响应
    pub fn markdown<S: Into<String>>(text: S) -> Self {
        Self {
            events: vec![ResponseEvent::text(text)],
            is_suggested_reply: None,
            content_type: Some(ContentType::TextMarkdown),
        }
    }
    
    /// 创建错误响应
    pub fn error<S: Into<String>>(message: S) -> Self {
        Self {
            events: vec![ResponseEvent::error(message)],
            is_suggested_reply: None,
            content_type: Some(ContentType::TextPlain),
        }
    }
    
    /// 创建空响应
    pub fn empty() -> Self {
        Self {
            events: vec![],
            is_suggested_reply: None,
            content_type: None,
        }
    }
}