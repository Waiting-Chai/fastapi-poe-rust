//! HTTP服务器模块
//! 
//! 基于axum框架实现Poe协议的HTTP服务器，提供完整的路由配置、中间件集成和服务器管理功能。

use axum::{
    extract::DefaultBodyLimit,
    http::{Method},
    middleware,
    routing::{get, post},
    Router,
};
use std::{
    net::SocketAddr,
    sync::Arc,
    time::Duration,
};
use tokio::{
    net::TcpListener,
    signal,
    time::timeout,
};
use tower::{
    limit::ConcurrencyLimitLayer,
    timeout::TimeoutLayer,
};
use tower_http::{
    cors::{Any, CorsLayer},
    trace::{DefaultMakeSpan, DefaultOnRequest, DefaultOnResponse, TraceLayer},
};
use tracing::{info, Level};

use crate::{
    auth::{auth_middleware, AuthConfig, AuthState},
    error::{PoeError, PoeResult},
    handler::{
        handle_cors_preflight, handle_poe_request, health_check, root_handler, BotHandler,
        HandlerConfig, HandlerState,
    },
};

/// 服务器配置
#[derive(Debug, Clone)]
pub struct ServerConfig {
    /// 服务器监听地址
    pub host: String,
    /// 服务器监听端口
    pub port: u16,
    /// 请求体大小限制（字节）
    pub max_body_size: usize,
    /// 请求超时时间（秒）
    pub request_timeout: u64,
    /// 并发连接数限制
    pub max_concurrent_requests: usize,
    /// 是否启用CORS
    pub enable_cors: bool,
    /// 是否启用请求日志
    pub enable_request_logging: bool,
    /// 优雅关闭超时时间（秒）
    pub graceful_shutdown_timeout: u64,
}

impl Default for ServerConfig {
    fn default() -> Self {
        Self {
            host: "0.0.0.0".to_string(),
            port: 8080,
            max_body_size: 10 * 1024 * 1024, // 10MB
            request_timeout: 30,
            max_concurrent_requests: 1000,
            enable_cors: true,
            enable_request_logging: true,
            graceful_shutdown_timeout: 30,
        }
    }
}

impl ServerConfig {
    /// 创建新的服务器配置
    pub fn new() -> Self {
        Self::default()
    }

    /// 设置监听地址
    pub fn with_host<S: Into<String>>(mut self, host: S) -> Self {
        self.host = host.into();
        self
    }

    /// 设置监听端口
    pub fn with_port(mut self, port: u16) -> Self {
        self.port = port;
        self
    }

    /// 设置请求体大小限制
    pub fn with_max_body_size(mut self, size: usize) -> Self {
        self.max_body_size = size;
        self
    }

    /// 设置请求超时时间
    pub fn with_request_timeout(mut self, timeout: u64) -> Self {
        self.request_timeout = timeout;
        self
    }

    /// 设置并发连接数限制
    pub fn with_max_concurrent_requests(mut self, max: usize) -> Self {
        self.max_concurrent_requests = max;
        self
    }

    /// 启用或禁用CORS
    pub fn with_cors(mut self, enable: bool) -> Self {
        self.enable_cors = enable;
        self
    }

    /// 启用或禁用请求日志
    pub fn with_request_logging(mut self, enable: bool) -> Self {
        self.enable_request_logging = enable;
        self
    }

    /// 设置优雅关闭超时时间
    pub fn with_graceful_shutdown_timeout(mut self, timeout: u64) -> Self {
        self.graceful_shutdown_timeout = timeout;
        self
    }

    /// 获取监听地址
    pub fn socket_addr(&self) -> SocketAddr {
        format!("{}:{}", self.host, self.port)
            .parse()
            .expect("Invalid socket address")
    }
}

/// Poe服务器
#[derive(Debug)]
pub struct PoeServer {
    config: ServerConfig,
    auth_config: AuthConfig,
    handler_config: HandlerConfig,
    bot_handler: Arc<dyn BotHandler + Send + Sync>,
}

impl PoeServer {
    /// 创建新的Poe服务器
    pub fn new(
        bot_handler: Arc<dyn BotHandler + Send + Sync>,
        auth_config: AuthConfig,
    ) -> Self {
        Self {
            config: ServerConfig::default(),
            auth_config,
            handler_config: HandlerConfig::default(),
            bot_handler,
        }
    }

    /// 设置服务器配置
    pub fn with_server_config(mut self, config: ServerConfig) -> Self {
        self.config = config;
        self
    }

    /// 设置处理器配置
    pub fn with_handler_config(mut self, config: HandlerConfig) -> Self {
        self.handler_config = config;
        self
    }

    /// 构建应用路由
    fn build_app(&self) -> Router {
        // 创建状态
        let handler_state = HandlerState {
            config: self.handler_config.clone(),
            bot_handler: self.bot_handler.clone(),
        };

        // 创建完整的路由，所有路由都使用相同的状态
        let mut app = Router::new()
            .route("/", get(root_handler).post(handle_poe_request))
            .route("/health", get(health_check))
            .route("/poe", post(handle_poe_request))
            .route("/query", post(handle_poe_request))
            .route("/settings", post(handle_poe_request))
            .route("/report_feedback", post(handle_poe_request))
            .route("/report_error", post(handle_poe_request))
            .with_state(handler_state)
            .layer(middleware::from_fn_with_state(
                AuthState::new(self.auth_config.clone()),
                auth_middleware,
            ));

        // CORS支持
        if self.config.enable_cors {
            let cors = CorsLayer::new()
                .allow_origin(Any)
                .allow_methods([
                    Method::GET,
                    Method::POST,
                    Method::OPTIONS,
                ])
                .allow_headers(Any)
                .max_age(Duration::from_secs(86400));

            app = app
                .route("/", axum::routing::options(handle_cors_preflight))
                .route("/poe", axum::routing::options(handle_cors_preflight))
                .route("/query", axum::routing::options(handle_cors_preflight))
                .route("/settings", axum::routing::options(handle_cors_preflight))
                .route("/report_feedback", axum::routing::options(handle_cors_preflight))
                .route("/report_error", axum::routing::options(handle_cors_preflight))
                .layer(cors);
        }

        // 中间件层
        app = app
            .layer(DefaultBodyLimit::max(self.config.max_body_size));

        // 请求日志
        if self.config.enable_request_logging {
            let trace_layer = TraceLayer::new_for_http()
                .make_span_with(DefaultMakeSpan::new().level(Level::INFO))
                .on_request(DefaultOnRequest::new().level(Level::INFO))
                .on_response(
                    DefaultOnResponse::new()
                        .level(Level::INFO)
                        .latency_unit(tower_http::LatencyUnit::Millis),
                );
            app = app.layer(trace_layer);
        }

        app
    }

    /// 启动服务器
    pub async fn serve(self) -> PoeResult<()> {
        let app = self.build_app();
        let addr = self.config.socket_addr();

        info!("Starting Poe server on {}", addr);
        info!("Server configuration: {:?}", self.config);
        info!("Handler configuration: {:?}", self.handler_config);

        // 创建TCP监听器
        let listener = TcpListener::bind(&addr)
            .await
            .map_err(|e| PoeError::internal(format!("Failed to bind to {}: {}", addr, e)))?;

        info!("Server listening on {}", addr);

        // 启动服务器并处理优雅关闭
        axum::serve(listener, app)
            .with_graceful_shutdown(shutdown_signal(self.config.graceful_shutdown_timeout))
            .await
            .map_err(|e| PoeError::internal(format!("Server error: {}", e)))?;

        info!("Server shutdown complete");
        Ok(())
    }

    /// 启动服务器（带自定义监听器）
    pub async fn serve_with_listener(self, listener: TcpListener) -> PoeResult<()> {
        let app = self.build_app();
        let addr = listener
            .local_addr()
            .map_err(|e| PoeError::internal(format!("Failed to get local address: {}", e)))?;

        info!("Starting Poe server on {}", addr);
        info!("Server configuration: {:?}", self.config);
        info!("Handler configuration: {:?}", self.handler_config);

        // 启动服务器并处理优雅关闭
        axum::serve(listener, app)
            .with_graceful_shutdown(shutdown_signal(self.config.graceful_shutdown_timeout))
            .await
            .map_err(|e| PoeError::internal(format!("Server error: {}", e)))?;

        info!("Server shutdown complete");
        Ok(())
    }
}

/// 优雅关闭信号处理
async fn shutdown_signal(timeout_secs: u64) {
    let ctrl_c = async {
        signal::ctrl_c()
            .await
            .expect("Failed to install Ctrl+C handler");
    };

    #[cfg(unix)]
    let terminate = async {
        signal::unix::signal(signal::unix::SignalKind::terminate())
            .expect("Failed to install signal handler")
            .recv()
            .await;
    };

    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();

    tokio::select! {
        _ = ctrl_c => {
            info!("Received Ctrl+C, starting graceful shutdown");
        },
        _ = terminate => {
            info!("Received terminate signal, starting graceful shutdown");
        },
    }

    // 等待一段时间让正在处理的请求完成
    if timeout_secs > 0 {
        info!("Waiting up to {} seconds for requests to complete", timeout_secs);
        let _ = timeout(Duration::from_secs(timeout_secs), async {
            // 这里可以添加额外的清理逻辑
            tokio::time::sleep(Duration::from_millis(100)).await;
        })
        .await;
    }
}

/// 服务器构建器
#[derive(Debug)]
pub struct ServerBuilder {
    server_config: ServerConfig,
    auth_config: Option<AuthConfig>,
    handler_config: HandlerConfig,
    bot_handler: Option<Arc<dyn BotHandler + Send + Sync>>,
}

impl Default for ServerBuilder {
    fn default() -> Self {
        Self::new()
    }
}

impl ServerBuilder {
    /// 创建新的服务器构建器
    pub fn new() -> Self {
        Self {
            server_config: ServerConfig::default(),
            auth_config: None,
            handler_config: HandlerConfig::default(),
            bot_handler: None,
        }
    }

    /// 设置服务器配置
    pub fn server_config(mut self, config: ServerConfig) -> Self {
        self.server_config = config;
        self
    }

    /// 设置认证配置
    pub fn auth_config(mut self, config: AuthConfig) -> Self {
        self.auth_config = Some(config);
        self
    }

    /// 设置处理器配置
    pub fn handler_config(mut self, config: HandlerConfig) -> Self {
        self.handler_config = config;
        self
    }

    /// 设置机器人处理器
    pub fn bot_handler(mut self, handler: Arc<dyn BotHandler + Send + Sync>) -> Self {
        self.bot_handler = Some(handler);
        self
    }

    /// 构建服务器
    pub fn build(self) -> PoeResult<PoeServer> {
        let bot_handler = self
            .bot_handler
            .ok_or_else(|| PoeError::configuration("Bot handler is required"))?;

        let auth_config = self
            .auth_config
            .ok_or_else(|| PoeError::configuration("Auth config is required"))?;

        Ok(PoeServer {
            config: self.server_config,
            auth_config,
            handler_config: self.handler_config,
            bot_handler,
        })
    }
}

/// 服务器工具函数
pub mod utils {
    use super::*;
    use std::env;

    /// 从环境变量获取服务器配置
    pub fn server_config_from_env() -> ServerConfig {
        let mut config = ServerConfig::default();

        if let Ok(host) = env::var("POE_SERVER_HOST") {
            config.host = host;
        }

        if let Ok(port) = env::var("POE_SERVER_PORT") {
            if let Ok(port) = port.parse::<u16>() {
                config.port = port;
            }
        }

        if let Ok(max_body_size) = env::var("POE_MAX_BODY_SIZE") {
            if let Ok(size) = max_body_size.parse::<usize>() {
                config.max_body_size = size;
            }
        }

        if let Ok(timeout) = env::var("POE_REQUEST_TIMEOUT") {
            if let Ok(timeout) = timeout.parse::<u64>() {
                config.request_timeout = timeout;
            }
        }

        if let Ok(max_concurrent) = env::var("POE_MAX_CONCURRENT_REQUESTS") {
            if let Ok(max) = max_concurrent.parse::<usize>() {
                config.max_concurrent_requests = max;
            }
        }

        config
    }

    /// 从环境变量获取认证配置
    pub fn auth_config_from_env() -> PoeResult<AuthConfig> {
        let access_key = env::var("POE_ACCESS_KEY")
            .map_err(|_| PoeError::configuration("POE_ACCESS_KEY environment variable is required"))?;

        let mut config = AuthConfig::new(access_key);

        if let Ok(strict_mode) = env::var("POE_STRICT_MODE") {
            config = config.with_strict_mode(strict_mode.parse().unwrap_or(false));
        }

        if let Ok(verify_signature) = env::var("POE_VERIFY_SIGNATURE") {
            config = config.with_signature_verification(verify_signature.parse().unwrap_or(false));
        }

        Ok(config)
    }

    /// 验证服务器配置
    pub fn validate_server_config(config: &ServerConfig) -> PoeResult<()> {
        if config.port == 0 {
            return Err(PoeError::configuration("Invalid port number"));
        }

        if config.max_body_size == 0 {
            return Err(PoeError::configuration("Max body size must be greater than 0"));
        }

        if config.request_timeout == 0 {
            return Err(PoeError::configuration("Request timeout must be greater than 0"));
        }

        if config.max_concurrent_requests == 0 {
            return Err(PoeError::configuration(
                "Max concurrent requests must be greater than 0",
            ));
        }

        Ok(())
    }

    /// 创建测试服务器
    #[cfg(test)]
    pub async fn create_test_server(
        bot_handler: Arc<dyn BotHandler + Send + Sync>,
    ) -> PoeResult<(PoeServer, SocketAddr)> {
        let auth_config = AuthConfig::new("test_access_key");
        let server_config = ServerConfig::new().with_port(0); // 使用随机端口

        let server = PoeServer::new(bot_handler, auth_config).with_server_config(server_config);

        let listener = TcpListener::bind("127.0.0.1:0")
            .await
            .map_err(|e| PoeError::internal(format!("Failed to bind test server: {}", e)))?;

        let addr = listener
            .local_addr()
            .map_err(|e| PoeError::internal(format!("Failed to get test server address: {}", e)))?;

        Ok((server, addr))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::handler::DefaultBotHandler;
    use std::sync::Arc;

    #[test]
    fn test_server_config_builder() {
        let config = ServerConfig::new()
            .with_host("127.0.0.1")
            .with_port(3000)
            .with_max_body_size(5 * 1024 * 1024)
            .with_request_timeout(60)
            .with_max_concurrent_requests(500)
            .with_cors(false)
            .with_request_logging(false);

        assert_eq!(config.host, "127.0.0.1");
        assert_eq!(config.port, 3000);
        assert_eq!(config.max_body_size, 5 * 1024 * 1024);
        assert_eq!(config.request_timeout, 60);
        assert_eq!(config.max_concurrent_requests, 500);
        assert!(!config.enable_cors);
        assert!(!config.enable_request_logging);
    }

    #[test]
    fn test_server_builder() {
        let bot_handler = Arc::new(DefaultBotHandler::new("Test Bot", "A test bot"));
        let auth_config = AuthConfig::new("test_key");

        let server = ServerBuilder::new()
            .bot_handler(bot_handler)
            .auth_config(auth_config)
            .build()
            .unwrap();

        assert_eq!(server.config.port, 8080); // 默认端口
    }

    #[test]
    fn test_server_builder_missing_handler() {
        let auth_config = AuthConfig::new("test_key");

        let result = ServerBuilder::new().auth_config(auth_config).build();

        assert!(result.is_err());
    }

    #[test]
    fn test_validate_server_config() {
        use utils::validate_server_config;

        let valid_config = ServerConfig::default();
        assert!(validate_server_config(&valid_config).is_ok());

        let invalid_config = ServerConfig {
            port: 0,
            ..Default::default()
        };
        assert!(validate_server_config(&invalid_config).is_err());
    }
}