//! 配置管理模块
//! 
//! 提供Poe机器人的配置管理功能，包括机器人配置、服务器配置和环境变量支持。

use serde::{Deserialize, Serialize};
use std::{
    collections::HashMap,
    env,
    fs,
    path::Path,
};

use crate::{
    error::{PoeError, PoeResult},
    types::BotSettings,
};

/// 机器人配置
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct BotConfig {
    /// 机器人名称
    pub name: String,
    /// 机器人描述
    pub description: String,
    /// 机器人版本
    pub version: String,
    /// 访问密钥
    pub access_key: String,
    /// 机器人设置
    pub settings: BotSettings,
    /// 服务器配置
    pub server: ServerConfig,
    /// 认证配置
    pub auth: AuthConfig,
    /// 日志配置
    pub logging: LoggingConfig,
    /// 限制配置
    pub limits: LimitsConfig,
    /// 自定义配置
    #[serde(default)]
    pub custom: HashMap<String, serde_json::Value>,
}

/// 服务器配置
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ServerConfig {
    /// 监听主机
    #[serde(default = "default_host")]
    pub host: String,
    /// 监听端口
    #[serde(default = "default_port")]
    pub port: u16,
    /// 请求体大小限制（字节）
    #[serde(default = "default_max_body_size")]
    pub max_body_size: usize,
    /// 请求超时时间（秒）
    #[serde(default = "default_request_timeout")]
    pub request_timeout: u64,
    /// 并发连接数限制
    #[serde(default = "default_max_concurrent_requests")]
    pub max_concurrent_requests: usize,
    /// 是否启用CORS
    #[serde(default = "default_enable_cors")]
    pub enable_cors: bool,
    /// 是否启用请求日志
    #[serde(default = "default_enable_request_logging")]
    pub enable_request_logging: bool,
    /// 优雅关闭超时时间（秒）
    #[serde(default = "default_graceful_shutdown_timeout")]
    pub graceful_shutdown_timeout: u64,
}

/// 认证配置
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuthConfig {
    /// 是否启用严格模式
    #[serde(default)]
    pub strict_mode: bool,
    /// 是否验证签名
    #[serde(default)]
    pub verify_signature: bool,
    /// 允许的用户代理模式
    #[serde(default)]
    pub allowed_user_agents: Vec<String>,
    /// 签名密钥（用于验证请求签名）
    pub signature_key: Option<String>,
}

/// 日志级别枚举
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
#[derive(Default)]
pub enum LogLevel {
    /// Trace level logging
    Trace,
    /// Debug level logging
    Debug,
    /// Info level logging
    #[default]
    Info,
    /// Warning level logging
    Warn,
    /// Error level logging
    Error,
}


/// 日志配置
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LoggingConfig {
    /// 日志级别
    #[serde(default = "default_log_level")]
    pub level: String,
    /// 是否启用结构化日志
    #[serde(default)]
    pub structured: bool,
    /// 日志格式
    #[serde(default = "default_log_format")]
    pub format: String,
    /// 日志文件路径（可选）
    pub file: Option<String>,
    /// 是否启用请求ID追踪
    #[serde(default = "default_enable_request_id")]
    pub enable_request_id: bool,
}

/// 限制配置
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LimitsConfig {
    /// 最大响应长度（字符数）
    #[serde(default = "default_max_response_length")]
    pub max_response_length: usize,
    /// 最大查询长度（字符数）
    #[serde(default = "default_max_query_length")]
    pub max_query_length: usize,
    /// 最大对话历史长度
    #[serde(default = "default_max_conversation_length")]
    pub max_conversation_length: usize,
    /// 响应超时时间（秒）
    #[serde(default = "default_response_timeout")]
    pub response_timeout: u64,
    /// 流式响应块大小
    #[serde(default = "default_stream_chunk_size")]
    pub stream_chunk_size: usize,
}

// 默认值函数
fn default_host() -> String {
    "0.0.0.0".to_string()
}

fn default_port() -> u16 {
    8080
}

fn default_max_body_size() -> usize {
    10 * 1024 * 1024 // 10MB
}

fn default_request_timeout() -> u64 {
    30
}

fn default_max_concurrent_requests() -> usize {
    1000
}

fn default_enable_cors() -> bool {
    true
}

fn default_enable_request_logging() -> bool {
    true
}

fn default_graceful_shutdown_timeout() -> u64 {
    30
}

fn default_log_level() -> String {
    "info".to_string()
}

fn default_log_format() -> String {
    "json".to_string()
}

fn default_enable_request_id() -> bool {
    true
}

fn default_max_response_length() -> usize {
    100_000
}

fn default_max_query_length() -> usize {
    10_000
}

fn default_max_conversation_length() -> usize {
    50
}

fn default_response_timeout() -> u64 {
    120
}

fn default_stream_chunk_size() -> usize {
    1024
}

impl Default for ServerConfig {
    fn default() -> Self {
        Self {
            host: default_host(),
            port: default_port(),
            max_body_size: default_max_body_size(),
            request_timeout: default_request_timeout(),
            max_concurrent_requests: default_max_concurrent_requests(),
            enable_cors: default_enable_cors(),
            enable_request_logging: default_enable_request_logging(),
            graceful_shutdown_timeout: default_graceful_shutdown_timeout(),
        }
    }
}

impl Default for AuthConfig {
    fn default() -> Self {
        Self {
            strict_mode: false,
            verify_signature: false,
            allowed_user_agents: vec![
                "Poe-Server-Bot-*".to_string(),
                "poe-server-bot-*".to_string(),
            ],
            signature_key: None,
        }
    }
}

impl Default for LoggingConfig {
    fn default() -> Self {
        Self {
            level: default_log_level(),
            structured: false,
            format: default_log_format(),
            file: None,
            enable_request_id: default_enable_request_id(),
        }
    }
}

impl Default for LimitsConfig {
    fn default() -> Self {
        Self {
            max_response_length: default_max_response_length(),
            max_query_length: default_max_query_length(),
            max_conversation_length: default_max_conversation_length(),
            response_timeout: default_response_timeout(),
            stream_chunk_size: default_stream_chunk_size(),
        }
    }
}

impl Default for BotConfig {
    fn default() -> Self {
        Self {
            name: "Poe Bot".to_string(),
            description: "A Poe server bot built with Rust".to_string(),
            version: "1.0.0".to_string(),
            access_key: String::new(),
            settings: BotSettings::default(),
            server: ServerConfig::default(),
            auth: AuthConfig::default(),
            logging: LoggingConfig::default(),
            limits: LimitsConfig::default(),
            custom: HashMap::new(),
        }
    }
}

impl BotConfig {
    /// 创建新的配置实例
    pub fn new<S: Into<String>>(name: S, description: S, access_key: S) -> Self {
        Self {
            name: name.into(),
            description: description.into(),
            version: "1.0.0".to_string(),
            access_key: access_key.into(),
            settings: BotSettings::default(),
            server: ServerConfig::default(),
            auth: AuthConfig::default(),
            logging: LoggingConfig::default(),
            limits: LimitsConfig::default(),
            custom: HashMap::new(),
        }
    }

    /// 设置机器人版本
    pub fn with_version<S: Into<String>>(mut self, version: S) -> Self {
        self.version = version.into();
        self
    }

    /// 设置机器人设置
    pub fn with_settings(mut self, settings: BotSettings) -> Self {
        self.settings = settings;
        self
    }

    /// 设置服务器配置
    pub fn with_server_config(mut self, config: ServerConfig) -> Self {
        self.server = config;
        self
    }

    /// 设置认证配置
    pub fn with_auth_config(mut self, config: AuthConfig) -> Self {
        self.auth = config;
        self
    }

    /// 设置日志配置
    pub fn with_logging_config(mut self, config: LoggingConfig) -> Self {
        self.logging = config;
        self
    }

    /// 设置限制配置
    pub fn with_limits_config(mut self, config: LimitsConfig) -> Self {
        self.limits = config;
        self
    }

    /// 添加自定义配置
    pub fn with_custom<K: Into<String>, V: Into<serde_json::Value>>(
        mut self,
        key: K,
        value: V,
    ) -> Self {
        self.custom.insert(key.into(), value.into());
        self
    }

    /// 从文件加载配置
    pub fn from_file<P: AsRef<Path>>(path: P) -> PoeResult<Self> {
        let content = fs::read_to_string(&path)
            .map_err(|e| PoeError::configuration(format!("Failed to read config file: {}", e)))?;

        let config: Self = match path.as_ref().extension().and_then(|s| s.to_str()) {
            Some("json") => serde_json::from_str(&content)
                .map_err(|e| PoeError::configuration(format!("Invalid JSON config: {}", e)))?,
            Some("toml") => toml::from_str(&content)
                .map_err(|e| PoeError::configuration(format!("Invalid TOML config: {}", e)))?,
            Some("yaml") | Some("yml") => serde_yaml::from_str(&content)
                .map_err(|e| PoeError::configuration(format!("Invalid YAML config: {}", e)))?,
            _ => {
                return Err(PoeError::configuration(
                    "Unsupported config file format. Use .json, .toml, or .yaml",
                ))
            }
        };

        Ok(config)
    }

    /// 保存配置到文件
    pub fn save_to_file<P: AsRef<Path>>(&self, path: P) -> PoeResult<()> {
        let content = match path.as_ref().extension().and_then(|s| s.to_str()) {
            Some("json") => serde_json::to_string_pretty(self)
                .map_err(|e| PoeError::configuration(format!("Failed to serialize to JSON: {}", e)))?,
            Some("toml") => toml::to_string_pretty(self)
                .map_err(|e| PoeError::configuration(format!("Failed to serialize to TOML: {}", e)))?,
            Some("yaml") | Some("yml") => serde_yaml::to_string(self)
                .map_err(|e| PoeError::configuration(format!("Failed to serialize to YAML: {}", e)))?,
            _ => {
                return Err(PoeError::configuration(
                    "Unsupported config file format. Use .json, .toml, or .yaml",
                ))
            }
        };

        fs::write(path, content)
            .map_err(|e| PoeError::configuration(format!("Failed to write config file: {}", e)))?;

        Ok(())
    }

    /// 从环境变量加载配置
    pub fn from_env() -> PoeResult<Self> {
        let name = env::var("POE_BOT_NAME")
            .unwrap_or_else(|_| "Poe Bot".to_string());
        let description = env::var("POE_BOT_DESCRIPTION")
            .unwrap_or_else(|_| "A Poe bot powered by Rust".to_string());
        let access_key = env::var("POE_ACCESS_KEY")
            .map_err(|_| PoeError::configuration("POE_ACCESS_KEY environment variable is required"))?;

        let mut config = Self::new(name, description, access_key);

        // 服务器配置
        if let Ok(host) = env::var("POE_SERVER_HOST") {
            config.server.host = host;
        }
        if let Ok(port) = env::var("POE_SERVER_PORT") {
            if let Ok(port) = port.parse() {
                config.server.port = port;
            }
        }
        if let Ok(max_body_size) = env::var("POE_MAX_BODY_SIZE") {
            if let Ok(size) = max_body_size.parse() {
                config.server.max_body_size = size;
            }
        }

        // 认证配置
        if let Ok(strict_mode) = env::var("POE_STRICT_MODE") {
            config.auth.strict_mode = strict_mode.parse().unwrap_or(false);
        }
        if let Ok(verify_signature) = env::var("POE_VERIFY_SIGNATURE") {
            config.auth.verify_signature = verify_signature.parse().unwrap_or(false);
        }
        if let Ok(signature_key) = env::var("POE_SIGNATURE_KEY") {
            config.auth.signature_key = Some(signature_key);
        }

        // 日志配置
        if let Ok(log_level) = env::var("POE_LOG_LEVEL") {
            config.logging.level = log_level;
        }
        if let Ok(log_file) = env::var("POE_LOG_FILE") {
            config.logging.file = Some(log_file);
        }

        // 限制配置
        if let Ok(max_response_length) = env::var("POE_MAX_RESPONSE_LENGTH") {
            if let Ok(length) = max_response_length.parse() {
                config.limits.max_response_length = length;
            }
        }
        if let Ok(response_timeout) = env::var("POE_RESPONSE_TIMEOUT") {
            if let Ok(timeout) = response_timeout.parse() {
                config.limits.response_timeout = timeout;
            }
        }

        Ok(config)
    }

    /// 合并配置
    pub fn merge(mut self, other: Self) -> Self {
        // 只合并非默认值
        if other.name != "Poe Bot" {
            self.name = other.name;
        }
        if other.description != "A Poe bot powered by Rust" {
            self.description = other.description;
        }
        if other.version != "1.0.0" {
            self.version = other.version;
        }
        if !other.access_key.is_empty() {
            self.access_key = other.access_key;
        }

        // 合并子配置
        self.server = self.server.merge(other.server);
        self.auth = self.auth.merge(other.auth);
        self.logging = self.logging.merge(other.logging);
        self.limits = self.limits.merge(other.limits);

        // 合并自定义配置
        for (key, value) in other.custom {
            self.custom.insert(key, value);
        }

        self
    }

    /// 验证配置
    pub fn validate(&self) -> PoeResult<()> {
        if self.name.is_empty() {
            return Err(PoeError::configuration("Bot name cannot be empty"));
        }

        if self.access_key.is_empty() {
            return Err(PoeError::configuration("Access key cannot be empty"));
        }

        if self.server.port == 0 {
            return Err(PoeError::configuration("Invalid server port"));
        }

        if self.server.max_body_size == 0 {
            return Err(PoeError::configuration("Max body size must be greater than 0"));
        }

        if self.limits.max_response_length == 0 {
            return Err(PoeError::configuration(
                "Max response length must be greater than 0",
            ));
        }

        Ok(())
    }

    /// 获取自定义配置值
    pub fn get_custom<T>(&self, key: &str) -> Option<T>
    where
        T: serde::de::DeserializeOwned,
    {
        self.custom
            .get(key)
            .and_then(|v| serde_json::from_value(v.clone()).ok())
    }
}

impl ServerConfig {
    /// 合并服务器配置
    pub fn merge(mut self, other: Self) -> Self {
        if other.host != default_host() {
            self.host = other.host;
        }
        if other.port != default_port() {
            self.port = other.port;
        }
        if other.max_body_size != default_max_body_size() {
            self.max_body_size = other.max_body_size;
        }
        if other.request_timeout != default_request_timeout() {
            self.request_timeout = other.request_timeout;
        }
        if other.max_concurrent_requests != default_max_concurrent_requests() {
            self.max_concurrent_requests = other.max_concurrent_requests;
        }
        if other.enable_cors != default_enable_cors() {
            self.enable_cors = other.enable_cors;
        }
        if other.enable_request_logging != default_enable_request_logging() {
            self.enable_request_logging = other.enable_request_logging;
        }
        if other.graceful_shutdown_timeout != default_graceful_shutdown_timeout() {
            self.graceful_shutdown_timeout = other.graceful_shutdown_timeout;
        }
        self
    }
}

impl AuthConfig {
    /// 合并认证配置
    pub fn merge(mut self, other: Self) -> Self {
        if other.strict_mode {
            self.strict_mode = other.strict_mode;
        }
        if other.verify_signature {
            self.verify_signature = other.verify_signature;
        }
        if !other.allowed_user_agents.is_empty() {
            self.allowed_user_agents = other.allowed_user_agents;
        }
        if other.signature_key.is_some() {
            self.signature_key = other.signature_key;
        }
        self
    }
}

impl LoggingConfig {
    /// 合并日志配置
    pub fn merge(mut self, other: Self) -> Self {
        if other.level != default_log_level() {
            self.level = other.level;
        }
        if other.structured {
            self.structured = other.structured;
        }
        if other.format != default_log_format() {
            self.format = other.format;
        }
        if other.file.is_some() {
            self.file = other.file;
        }
        if other.enable_request_id != default_enable_request_id() {
            self.enable_request_id = other.enable_request_id;
        }
        self
    }
}

impl LimitsConfig {
    /// 合并限制配置
    pub fn merge(mut self, other: Self) -> Self {
        if other.max_response_length != default_max_response_length() {
            self.max_response_length = other.max_response_length;
        }
        if other.max_query_length != default_max_query_length() {
            self.max_query_length = other.max_query_length;
        }
        if other.max_conversation_length != default_max_conversation_length() {
            self.max_conversation_length = other.max_conversation_length;
        }
        if other.response_timeout != default_response_timeout() {
            self.response_timeout = other.response_timeout;
        }
        if other.stream_chunk_size != default_stream_chunk_size() {
            self.stream_chunk_size = other.stream_chunk_size;
        }
        self
    }
}

/// 配置构建器
#[derive(Debug, Default)]
pub struct ConfigBuilder {
    config: Option<BotConfig>,
}

impl ConfigBuilder {
    /// 创建新的配置构建器
    pub fn new() -> Self {
        Self::default()
    }

    /// 从基础配置开始
    pub fn from_config(config: BotConfig) -> Self {
        Self {
            config: Some(config),
        }
    }

    /// 从环境变量加载
    pub fn from_env(mut self) -> PoeResult<Self> {
        let env_config = BotConfig::from_env()?;
        self.config = Some(match self.config {
            Some(config) => config.merge(env_config),
            None => env_config,
        });
        Ok(self)
    }

    /// 从文件加载
    pub fn from_file<P: AsRef<Path>>(mut self, path: P) -> PoeResult<Self> {
        let file_config = BotConfig::from_file(path)?;
        self.config = Some(match self.config {
            Some(config) => config.merge(file_config),
            None => file_config,
        });
        Ok(self)
    }

    /// 设置基本信息
    pub fn with_basic_info<S: Into<String>>(
        mut self,
        name: S,
        description: S,
        access_key: S,
    ) -> Self {
        let basic_config = BotConfig::new(name, description, access_key);
        self.config = Some(match self.config {
            Some(config) => config.merge(basic_config),
            None => basic_config,
        });
        self
    }

    /// 构建配置
    pub fn build(self) -> PoeResult<BotConfig> {
        let config = self
            .config
            .ok_or_else(|| PoeError::configuration("No configuration provided"))?;
        config.validate()?;
        Ok(config)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::env;
    use tempfile::NamedTempFile;

    #[test]
    fn test_bot_config_creation() {
        let config = BotConfig::new("Test Bot", "A test bot", "test_key");
        assert_eq!(config.name, "Test Bot");
        assert_eq!(config.description, "A test bot");
        assert_eq!(config.access_key, "test_key");
        assert_eq!(config.version, "1.0.0");
    }

    #[test]
    fn test_config_builder() {
        let config = BotConfig::new("Test Bot", "A test bot", "test_key")
            .with_version("2.0.0")
            .with_custom("custom_key", "custom_value");

        assert_eq!(config.version, "2.0.0");
        assert_eq!(config.get_custom::<String>("custom_key"), Some("custom_value".to_string()));
    }

    #[test]
    fn test_config_validation() {
        let valid_config = BotConfig::new("Test Bot", "A test bot", "test_key");
        assert!(valid_config.validate().is_ok());

        let invalid_config = BotConfig::new("", "A test bot", "test_key");
        assert!(invalid_config.validate().is_err());
    }

    #[test]
    fn test_config_merge() {
        let config1 = BotConfig::new("Bot 1", "Description 1", "key1")
            .with_version("1.0.0");
        let config2 = BotConfig::new("Bot 2", "Description 2", "key2")
            .with_version("2.0.0");

        let merged = config1.merge(config2);
        assert_eq!(merged.name, "Bot 2");
        assert_eq!(merged.version, "2.0.0");
        assert_eq!(merged.access_key, "key2");
    }

    #[test]
    fn test_config_from_env() {
        env::set_var("POE_BOT_NAME", "Env Bot");
        env::set_var("POE_BOT_DESCRIPTION", "Bot from env");
        env::set_var("POE_ACCESS_KEY", "env_key");
        env::set_var("POE_SERVER_PORT", "9000");

        let config = BotConfig::from_env().unwrap();
        assert_eq!(config.name, "Env Bot");
        assert_eq!(config.description, "Bot from env");
        assert_eq!(config.access_key, "env_key");
        assert_eq!(config.server.port, 9000);

        // 清理环境变量
        env::remove_var("POE_BOT_NAME");
        env::remove_var("POE_BOT_DESCRIPTION");
        env::remove_var("POE_ACCESS_KEY");
        env::remove_var("POE_SERVER_PORT");
    }

    #[test]
    fn test_config_file_operations() {
        let config = BotConfig::new("File Bot", "Bot from file", "file_key")
            .with_version("3.0.0");

        // 测试JSON格式
        let json_file = NamedTempFile::with_suffix(".json").unwrap();
        config.save_to_file(json_file.path()).unwrap();
        let loaded_config = BotConfig::from_file(json_file.path()).unwrap();
        assert_eq!(loaded_config.name, "File Bot");
        assert_eq!(loaded_config.version, "3.0.0");
    }

    #[test]
    fn test_config_builder_pattern() {
        env::set_var("POE_BOT_NAME", "Env Bot");
        env::set_var("POE_ACCESS_KEY", "builder_key");

        let config = ConfigBuilder::new()
            .with_basic_info("Builder Bot", "Bot from builder", "basic_key")
            .from_env()
            .unwrap()
            .build()
            .unwrap();

        // 环境变量应该覆盖基本配置
        assert_eq!(config.name, "Env Bot");
        assert_eq!(config.access_key, "builder_key");

        env::remove_var("POE_BOT_NAME");
        env::remove_var("POE_ACCESS_KEY");
    }
}