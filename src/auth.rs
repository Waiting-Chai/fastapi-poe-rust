//! 认证中间件模块
//! 
//! 实现Poe协议要求的认证机制，包括Bearer token验证和请求签名验证。
//! 提供中间件函数用于axum路由保护。

use axum::{
    extract::{Request, State},
    http::{HeaderMap, HeaderValue, StatusCode, header::AUTHORIZATION},
    middleware::Next,
    response::{IntoResponse, Response},
};
use std::collections::HashMap;
use tracing::{debug, warn};

use crate::error::{PoeError, PoeResult};

/// 认证配置
#[derive(Debug, Clone)]
pub struct AuthConfig {
    /// 访问密钥
    pub access_key: String,
    /// 是否启用严格模式（验证所有请求头）
    pub strict_mode: bool,
    /// 允许的用户代理列表（可选）
    pub allowed_user_agents: Option<Vec<String>>,
    /// 是否验证请求签名
    pub verify_signature: bool,
}

impl AuthConfig {
    /// 创建新的认证配置
    pub fn new<S: Into<String>>(access_key: S) -> Self {
        Self {
            access_key: access_key.into(),
            strict_mode: false,
            allowed_user_agents: None,
            verify_signature: false,
        }
    }

    /// 启用严格模式
    pub fn with_strict_mode(mut self, strict: bool) -> Self {
        self.strict_mode = strict;
        self
    }

    /// 设置允许的用户代理
    pub fn with_allowed_user_agents(mut self, agents: Vec<String>) -> Self {
        self.allowed_user_agents = Some(agents);
        self
    }

    /// 启用签名验证
    pub fn with_signature_verification(mut self, verify: bool) -> Self {
        self.verify_signature = verify;
        self
    }
}

/// 认证中间件状态
#[derive(Debug, Clone)]
pub struct AuthState {
    /// Authentication configuration
    pub config: AuthConfig,
}

impl AuthState {
    /// Create a new AuthState with the given configuration
    pub fn new(config: AuthConfig) -> Self {
        Self { config }
    }
}

/// 认证信息
#[derive(Debug, Clone)]
pub struct AuthInfo {
    /// 访问令牌
    pub access_token: String,
    /// 用户代理
    pub user_agent: Option<String>,
    /// 请求来源IP
    pub remote_addr: Option<String>,
    /// 额外的认证数据
    pub extra_data: HashMap<String, String>,
}

/// 从请求头中提取Bearer token
fn extract_bearer_token(headers: &HeaderMap) -> Option<String> {
    headers
        .get(AUTHORIZATION)?
        .to_str()
        .ok()?
        .strip_prefix("Bearer ")
        .map(|token| token.to_string())
}

/// 验证用户代理
fn validate_user_agent(
    headers: &HeaderMap,
    allowed_agents: &Option<Vec<String>>,
) -> PoeResult<Option<String>> {
    let user_agent = headers
        .get("user-agent")
        .and_then(|h| h.to_str().ok())
        .map(|s| s.to_string());

    if let Some(allowed) = allowed_agents {
        if let Some(ref agent) = user_agent {
            if !allowed.iter().any(|a| agent.contains(a)) {
                return Err(PoeError::authentication(format!(
                    "User agent '{}' not allowed",
                    agent
                )));
            }
        } else {
            return Err(PoeError::authentication("Missing User-Agent header"));
        }
    }

    Ok(user_agent)
}

/// 验证请求签名（如果启用）
fn verify_request_signature(
    _headers: &HeaderMap,
    _body: &[u8],
    _secret: &str,
) -> PoeResult<()> {
    // TODO: 实现请求签名验证
    // 这里应该实现HMAC-SHA256签名验证
    // 1. 从headers中提取签名
    // 2. 使用secret和请求体计算期望的签名
    // 3. 比较签名是否匹配
    
    debug!("Request signature verification not implemented yet");
    Ok(())
}

/// 验证访问令牌
fn validate_access_token(token: &str, expected: &str) -> PoeResult<()> {
    if token != expected {
        warn!("Invalid access token provided");
        return Err(PoeError::authentication("Invalid access token"));
    }
    Ok(())
}

/// 认证中间件函数
/// 
/// 验证请求的认证信息，包括Bearer token和其他安全检查。
pub async fn auth_middleware(
    State(auth_state): State<AuthState>,
    mut request: Request,
    next: Next,
) -> Result<Response, PoeError> {
    let headers = request.headers();
    let config = &auth_state.config;

    debug!("Processing authentication for request");

    // 1. 提取并验证Bearer token
    let token = extract_bearer_token(headers)
        .ok_or_else(|| PoeError::authentication("Missing or invalid Authorization header"))?;
    validate_access_token(&token, &config.access_key)?;

    // 2. 验证用户代理（如果配置了）
    let user_agent = validate_user_agent(headers, &config.allowed_user_agents)?;

    // 3. 验证请求签名（如果启用）
    if config.verify_signature {
        // 注意：这里需要读取请求体，但axum的中间件中读取body比较复杂
        // 实际实现中可能需要在handler中进行签名验证
        verify_request_signature(headers, &[], &config.access_key)?;
    }

    // 4. 严格模式下的额外检查
    if config.strict_mode {
        // 检查必需的请求头
        if headers.get("content-type").is_none() {
            return Err(PoeError::authentication(
                "Missing Content-Type header in strict mode",
            ));
        }

        // 检查请求方法
        if !matches!(request.method().as_str(), "POST" | "GET") {
            return Err(PoeError::authentication(format!(
                "Method {} not allowed in strict mode",
                request.method()
            )));
        }
    }

    // 5. 创建认证信息并添加到请求扩展中
    let auth_info = AuthInfo {
        access_token: token,
        user_agent,
        remote_addr: headers
            .get("x-forwarded-for")
            .or_else(|| headers.get("x-real-ip"))
            .and_then(|h| h.to_str().ok())
            .map(|s| s.to_string()),
        extra_data: HashMap::new(),
    };

    request.extensions_mut().insert(auth_info);

    debug!("Authentication successful");

    // 继续处理请求
    Ok(next.run(request).await)
}

/// 可选的认证中间件（允许未认证的请求通过）
pub async fn optional_auth_middleware(
    State(auth_state): State<AuthState>,
    mut request: Request,
    next: Next,
) -> Response {
    let headers = request.headers();
    
    // 尝试提取认证信息，但不强制要求
    if let Some(token) = extract_bearer_token(headers) {
        if validate_access_token(&token, &auth_state.config.access_key).is_ok() {
            let user_agent = validate_user_agent(headers, &auth_state.config.allowed_user_agents)
                .unwrap_or(None);
            
            let auth_info = AuthInfo {
                access_token: token,
                user_agent,
                remote_addr: headers
                    .get("x-forwarded-for")
                    .or_else(|| headers.get("x-real-ip"))
                    .and_then(|h| h.to_str().ok())
                    .map(|s| s.to_string()),
                extra_data: HashMap::new(),
            };
            
            request.extensions_mut().insert(auth_info);
        }
    }
    
    next.run(request).await
}

/// 从请求中获取认证信息
pub fn get_auth_info(request: &Request) -> Option<&AuthInfo> {
    request.extensions().get::<AuthInfo>()
}

/// 从HeaderMap中获取认证信息（用于已认证的请求）
pub fn get_auth_info_from_headers(headers: &HeaderMap) -> Option<AuthInfo> {
    let token = extract_bearer_token(headers)?;
    
    let user_agent = headers
        .get("user-agent")
        .and_then(|h| h.to_str().ok())
        .map(|s| s.to_string());
    
    let remote_addr = headers
        .get("x-forwarded-for")
        .or_else(|| headers.get("x-real-ip"))
        .and_then(|h| h.to_str().ok())
        .map(|s| s.to_string());
    
    Some(AuthInfo {
        access_token: token,
        user_agent,
        remote_addr,
        extra_data: HashMap::new(),
    })
}

/// 创建认证错误响应
pub fn create_auth_error_response(message: &str) -> Response {
    let error = PoeError::authentication(message);
    error.into_response()
}

/// 认证工具函数
pub mod utils {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    /// 生成访问令牌（用于测试）
    pub fn generate_access_token() -> String {
        let timestamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_secs();
        format!("poe_access_token_{}", timestamp)
    }

    /// 验证令牌格式
    pub fn validate_token_format(token: &str) -> bool {
        // 基本的令牌格式验证
        !token.is_empty() 
            && token.len() >= 10 
            && token.len() <= 256
            && token.chars().all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
    }

    /// 检查请求是否来自Poe平台
    pub fn is_poe_request(headers: &HeaderMap) -> bool {
        headers
            .get("user-agent")
            .and_then(|h| h.to_str().ok())
            .map(|ua| ua.contains("Poe") || ua.contains("poe"))
            .unwrap_or(false)
    }

    /// 提取客户端IP地址
    pub fn extract_client_ip(headers: &HeaderMap) -> Option<String> {
        headers
            .get("x-forwarded-for")
            .or_else(|| headers.get("x-real-ip"))
            .or_else(|| headers.get("cf-connecting-ip"))
            .and_then(|h| h.to_str().ok())
            .map(|ip| {
                // 如果是逗号分隔的IP列表，取第一个
                ip.split(',').next().unwrap_or(ip).trim().to_string()
            })
    }

    /// 创建CORS预检响应
    pub fn create_cors_preflight_response() -> Response {
        let mut response = Response::new(axum::body::Body::empty());
        let headers = response.headers_mut();
        
        headers.insert(
            "access-control-allow-origin",
            HeaderValue::from_static("*"),
        );
        headers.insert(
            "access-control-allow-methods",
            HeaderValue::from_static("GET, POST, OPTIONS"),
        );
        headers.insert(
            "access-control-allow-headers",
            HeaderValue::from_static("authorization, content-type, user-agent"),
        );
        headers.insert(
            "access-control-max-age",
            HeaderValue::from_static("86400"),
        );
        
        *response.status_mut() = StatusCode::OK;
        response
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::http::{HeaderMap, HeaderValue};

    #[test]
    fn test_extract_bearer_token() {
        let mut headers = HeaderMap::new();
        headers.insert(
            "authorization",
            HeaderValue::from_static("Bearer test_token_123"),
        );

        let token = extract_bearer_token(&headers).unwrap();
        assert_eq!(token, "test_token_123");
    }

    #[test]
    fn test_extract_bearer_token_missing() {
        let headers = HeaderMap::new();
        let result = extract_bearer_token(&headers);
        assert!(result.is_none());
    }

    #[test]
    fn test_extract_bearer_token_invalid_scheme() {
        let mut headers = HeaderMap::new();
        headers.insert(
            "authorization",
            HeaderValue::from_static("Basic dGVzdDp0ZXN0"),
        );

        let result = extract_bearer_token(&headers);
        assert!(result.is_none());
    }

    #[test]
    fn test_validate_access_token() {
        let result = validate_access_token("correct_token", "correct_token");
        assert!(result.is_ok());

        let result = validate_access_token("wrong_token", "correct_token");
        assert!(result.is_err());
    }

    #[test]
    fn test_validate_token_format() {
        use utils::validate_token_format;
        
        assert!(validate_token_format("valid_token_123"));
        assert!(validate_token_format("another-valid-token"));
        assert!(!validate_token_format(""));
        assert!(!validate_token_format("short"));
        assert!(!validate_token_format("invalid@token"));
    }

    #[test]
    fn test_auth_config_builder() {
        let config = AuthConfig::new("test_key")
            .with_strict_mode(true)
            .with_signature_verification(true)
            .with_allowed_user_agents(vec!["Poe".to_string()]);

        assert_eq!(config.access_key, "test_key");
        assert!(config.strict_mode);
        assert!(config.verify_signature);
        assert!(config.allowed_user_agents.is_some());
    }
}