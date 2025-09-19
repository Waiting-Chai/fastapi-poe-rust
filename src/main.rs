//! Poe Rust SDK 示例应用
//!
//! 这个示例展示了如何使用Poe Rust SDK创建一个功能完整的机器人服务器。
//! 包含了基本的查询处理、设置配置、错误处理和流式响应等功能。

use async_trait::async_trait;
use std::{
    collections::HashMap,
    env,
    sync::Arc,
};
use tracing::{info, warn, error};

use poe_rust_sdk::{
    // 核心类型
    BotHandler, PoeServer, BotConfig,
    server::ServerConfig,
    QueryRequest, ReportFeedbackRequest, ReportErrorRequest,
    SettingsResponse, PoeResponse,
    auth::AuthConfig,
    
    // 错误处理
    PoeResult, PoeError,
    
    // 工具函数
    validate_query_request, create_settings_response,
    
    // 常量
    DEFAULT_PORT, VERSION,
};

/// 示例机器人实现
/// 
/// 这个机器人展示了各种功能：
/// - 基本的文本响应
/// - 流式响应
/// - 命令处理
/// - 错误处理
/// - 设置配置
#[derive(Clone, Debug)]
struct ExampleBot {
    name: String,
    version: String,
    capabilities: Vec<String>,
}

impl ExampleBot {
    /// 创建新的示例机器人
    fn new() -> Self {
        Self {
            name: "ExampleBot".to_string(),
            version: VERSION.to_string(),
            capabilities: vec![
                "text_generation".to_string(),
                "conversation".to_string(),
                "streaming".to_string(),
                "commands".to_string(),
            ],
        }
    }
    
    /// 处理特殊命令
    fn handle_command(&self, command: &str, args: &[&str]) -> PoeResult<String> {
        match command {
            "help" => Ok(self.get_help_text()),
            "version" => Ok(format!("Bot version: {}", self.version)),
            "capabilities" => Ok(format!("Capabilities: {}", self.capabilities.join(", "))),
            "echo" => {
                if args.is_empty() {
                    Ok("Echo command requires arguments. Usage: /echo <text>".to_string())
                } else {
                    Ok(format!("Echo: {}", args.join(" ")))
                }
            },
            "time" => {
                let now = chrono::Utc::now();
                Ok(format!("Current time: {}", now.format("%Y-%m-%d %H:%M:%S UTC")))
            },
            "random" => {
                use rand::Rng;
                let mut rng = rand::rng();
                let number: u32 = rng.random_range(1..=100);
                Ok(format!("Random number: {}", number))
            },
            "stream" => {
                Ok("Starting streaming response...".to_string())
            },
            _ => Err(PoeError::invalid_request(format!(
                "Unknown command: {}. Type /help for available commands.",
                command
            ))),
        }
    }
    
    /// 获取帮助文本
    fn get_help_text(&self) -> String {
        format!(
            "Welcome to {}!\n\n\
            Available commands:\n\
            /help - Show this help message\n\
            /version - Show bot version\n\
            /capabilities - Show bot capabilities\n\
            /echo <text> - Echo the provided text\n\
            /time - Show current time\n\
            /random - Generate a random number\n\
            /stream - Demonstrate streaming response\n\n\
            You can also just chat normally, and I'll respond to your messages!",
            self.name
        )
    }
    

    
    /// 生成智能回复
    fn generate_smart_response(&self, query: &str) -> String {
        let query_lower = query.to_lowercase();
        
        // 简单的关键词匹配
        if query_lower.contains("hello") || query_lower.contains("hi") {
            "Hello! How can I help you today?".to_string()
        } else if query_lower.contains("how are you") {
            "I'm doing great, thank you for asking! How are you?".to_string()
        } else if query_lower.contains("weather") {
            "I don't have access to real-time weather data, but you can check your local weather service for current conditions.".to_string()
        } else if query_lower.contains("joke") {
            "Why don't scientists trust atoms? Because they make up everything!".to_string()
        } else if query_lower.contains("thank") {
            "You're welcome! I'm happy to help.".to_string()
        } else if query_lower.contains("bye") || query_lower.contains("goodbye") {
            "Goodbye! Have a great day!".to_string()
        } else {
            format!(
                "I received your message: \"{}\". I'm a simple example bot, so I can only provide basic responses. Try using commands like /help to see what I can do!",
                query
            )
        }
    }
}

#[async_trait]
impl BotHandler for ExampleBot {
    /// 处理查询请求
    async fn handle_query(
        &self,
        request: &QueryRequest,
    ) -> PoeResult<PoeResponse> {
        info!(
            "Handling query from user {} in conversation {}: {}",
            request.user_id, request.conversation_id, request.query
        );
        
        // 验证请求
        validate_query_request(request)?;
        
        let query = request.query.trim();
        
        // 处理命令
        if let Some(stripped) = query.strip_prefix('/') {
            let parts: Vec<&str> = stripped.split_whitespace().collect();
            if let Some(command) = parts.first() {
                let args = &parts[1..];
                
                match self.handle_command(command, args) {
                    Ok(response_text) => {
                        return Ok(PoeResponse::text(response_text));
                    }
                    Err(e) => {
                        warn!("Command error: {}", e);
                        return Ok(PoeResponse::text(e.to_string()));
                    }
                }
            }
        }
        
        // 生成智能回复
        let response_text = self.generate_smart_response(query);
        Ok(PoeResponse::text(response_text))
    }
    
    /// 处理设置请求
    async fn handle_settings(&self) -> PoeResult<SettingsResponse> {
        info!("Handling settings request");
        
        let mut server_bot_dependencies = HashMap::new();
        server_bot_dependencies.insert("ExampleBot".to_string(), 1);
        
        let introduction_message = Some(format!(
            "Hello! I'm {}, an example bot built with the Poe Rust SDK.\n\n\
            I can help you with:\n\
            • Basic conversation\n\
            • Command execution (type /help for commands)\n\
            • Streaming responses\n\
            • Error handling demonstrations\n\n\
            Try asking me something or use a command like /help!",
            self.name
        ));
        
        Ok(create_settings_response(
            server_bot_dependencies,
            true,
            introduction_message,
        ))
    }
    
    /// 处理反馈报告
    async fn handle_report_feedback(&self, request: &ReportFeedbackRequest) -> PoeResult<()> {
        info!(
            "Received {} feedback for message {}",
            request.feedback_type, request.message_id
        );
        
        // 在实际应用中，这里可以记录反馈到数据库或分析系统
        match request.feedback_type.as_str() {
            "like" => info!("Positive feedback received"),
            "dislike" => info!("Negative feedback received - consider improving responses"),
            _ => warn!("Unknown feedback type: {}", request.feedback_type),
        }
        
        Ok(())
    }
    
    /// 处理错误报告
    async fn handle_report_error(&self, request: &ReportErrorRequest) -> PoeResult<()> {
        info!(
            "Received error report for message {:?}: {}",
            request.message_id, request.message
        );
        
        // 在实际应用中，这里可以记录错误到监控系统
        // 例如发送到Sentry、记录到日志文件等
        
        Ok(())
    }
}

/// 从环境变量加载配置
fn load_config_from_environment() -> PoeResult<(BotConfig, ServerConfig)> {
    let bot_config = BotConfig::new(
        env::var("POE_BOT_NAME")
            .unwrap_or_else(|_| "ExampleBot".to_string()),
        "A simple example bot for Poe Rust SDK".to_string(),
        env::var("POE_ACCESS_KEY")
            .unwrap_or_else(|_| "your-access-key-here".to_string())
    );
    
    let server_config = ServerConfig {
        host: env::var("POE_HOST")
            .unwrap_or_else(|_| "0.0.0.0".to_string()),
        port: env::var("POE_PORT")
            .unwrap_or_else(|_| DEFAULT_PORT.to_string())
            .parse()
            .unwrap_or(DEFAULT_PORT),
        request_timeout: env::var("POE_REQUEST_TIMEOUT")
            .unwrap_or_else(|_| "600".to_string())
            .parse()
            .unwrap_or(600),
        max_body_size: env::var("POE_MAX_REQUEST_SIZE")
            .unwrap_or_else(|_| "104857600".to_string()) // 100MB
            .parse()
            .unwrap_or(100 * 1024 * 1024),
        max_concurrent_requests: 100,
        enable_cors: true,
        enable_request_logging: true,
        graceful_shutdown_timeout: 30,
    };
    
    Ok((bot_config, server_config))
}

/// 设置优雅关闭
async fn setup_graceful_shutdown() {
    let ctrl_c = async {
        tokio::signal::ctrl_c()
            .await
            .expect("Failed to install Ctrl+C handler");
    };
    
    #[cfg(unix)]
    let terminate = async {
        tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate())
            .expect("Failed to install signal handler")
            .recv()
            .await;
    };
    
    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();
    
    tokio::select! {
        _ = ctrl_c => {
            info!("Received Ctrl+C, shutting down gracefully...");
        },
        _ = terminate => {
            info!("Received terminate signal, shutting down gracefully...");
        },
    }
}

/// 打印启动信息
fn print_startup_info(bot_config: &BotConfig, server_config: &ServerConfig) {
    println!("🤖 Poe Rust SDK Example Bot");
    println!("📦 SDK Version: {}", VERSION);
    println!("🏷️  Bot Name: {}", bot_config.name);
    println!("🌐 Server: http://{}:{}", server_config.host, server_config.port);
    println!("⏱️  Request Timeout: {}s", server_config.request_timeout);
    println!("📊 Max Body Size: {} bytes", server_config.max_body_size);
    println!();
    println!("💡 Environment Variables:");
    println!("   POE_ACCESS_KEY - Your Poe access key");
    println!("   POE_BOT_NAME - Bot name (default: ExampleBot)");
    println!("   POE_HOST - Server host (default: 0.0.0.0)");
    println!("   POE_PORT - Server port (default: {})", DEFAULT_PORT);
    println!("   POE_LOG_LEVEL - Log level (default: info)");
    println!();
    println!("🚀 Starting server...");
}

#[tokio::main]
async fn main() -> PoeResult<()> {
    // 初始化SDK
    poe_rust_sdk::init()?;
    
    // 加载配置
    let (bot_config, server_config) = load_config_from_environment()?;
    
    // 打印启动信息
    print_startup_info(&bot_config, &server_config);
    
    // 创建机器人实例
    let bot = ExampleBot::new();
    
    // 创建认证配置
    let auth_config = AuthConfig::new(bot_config.access_key.clone());
    
    // 创建服务器
    let server = PoeServer::new(Arc::new(bot), auth_config)
        .with_server_config(server_config);
    
    // 设置优雅关闭
    let server_handle = tokio::spawn(async move {
        if let Err(e) = server.serve().await {
            error!("Server error: {}", e);
        }
    });
    
    // 等待关闭信号
    setup_graceful_shutdown().await;
    
    // 停止服务器
    server_handle.abort();
    
    info!("Server stopped");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[allow(unused_imports)]
    use std::collections::HashMap;
    use poe_rust_sdk::types::{SettingsRequest, ReportFeedbackRequest, ReportErrorRequest};
    
    #[tokio::test]
    async fn test_example_bot_creation() {
        let bot = ExampleBot::new();
        assert_eq!(bot.name, "ExampleBot");
        assert!(!bot.capabilities.is_empty());
    }
    
    #[tokio::test]
    async fn test_command_handling() {
        let bot = ExampleBot::new();
        
        // 测试帮助命令
        let help_result = bot.handle_command("help", &[]);
        assert!(help_result.is_ok());
        assert!(help_result.unwrap().contains("Available commands"));
        
        // 测试版本命令
        let version_result = bot.handle_command("version", &[]);
        assert!(version_result.is_ok());
        assert!(version_result.unwrap().contains("Bot version"));
        
        // 测试echo命令
        let echo_result = bot.handle_command("echo", &["hello", "world"]);
        assert!(echo_result.is_ok());
        assert_eq!(echo_result.unwrap(), "Echo: hello world");
        
        // 测试未知命令
        let unknown_result = bot.handle_command("unknown", &[]);
        assert!(unknown_result.is_err());
    }
    
    #[tokio::test]
    async fn test_smart_response() {
        let bot = ExampleBot::new();
        
        let hello_response = bot.generate_smart_response("Hello there!");
        assert!(hello_response.contains("Hello"));
        
        let weather_response = bot.generate_smart_response("What's the weather like?");
        assert!(weather_response.contains("weather"));
        
        let joke_response = bot.generate_smart_response("Tell me a joke");
        assert!(joke_response.contains("atoms"));
    }
    
    #[tokio::test]
    async fn test_settings_handling() {
        let bot = ExampleBot::new();
        let _request = SettingsRequest {
            setting_type: Some("general".to_string()),
            parameters: None,
        };
        
        let result = bot.handle_settings().await;
        assert!(result.is_ok());
        
        let settings = result.unwrap();
        assert!(settings.allow_attachments);
        assert!(settings.introduction_message.is_some());
        assert!(settings.server_bot_dependencies.contains_key("ExampleBot"));
    }
    
    #[tokio::test]
    async fn test_feedback_handling() {
        let bot = ExampleBot::new();
        let request = ReportFeedbackRequest {
            feedback_type: "like".to_string(),
            message_id: "test_msg".to_string(),
            content: None,
            rating: None,
        };
        
        let result = bot.handle_report_feedback(&request).await;
        assert!(result.is_ok());
    }
    
    #[tokio::test]
    async fn test_error_reporting() {
        let bot = ExampleBot::new();
        let request = ReportErrorRequest {
            error_type: "test_error".to_string(),
            message: "Test error".to_string(),
            message_id: Some("test_msg".to_string()),
            details: None,
        };
        
        let result = bot.handle_report_error(&request).await;
        assert!(result.is_ok());
    }
}