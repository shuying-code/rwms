// ============================================
// 认证应用服务
// 处理用户登录、管理员登录、用户登出
// JWT token 生成逻辑内联，不依赖 infrastructure 层
// ============================================

use std::sync::Arc; // 引入模块 std::sync::Arc
use serde::Serialize; // 引入模块 serde::Serialize
use rwms_domain::repository::user_repo::UserRepository; // 引入模块 rwms_domain::repository::user_repo::U...
use crate::error::ServiceError; // 引入模块 crate::error::ServiceError

/// JWT Token 载荷（仅在 auth_service 内部使用）
#[derive(Serialize)] // 派生常用特征实现
struct TokenClaims { // 定义结构体 TokenClaims
    user_id: String, // 字段/参数 user_id
    username: String, // 字段/参数 username
    role: String, // 字段/参数 role
    exp: u64, // 字段/参数 exp
} // 结束代码块

/// 生成 JWT Token
fn generate_token(user_id: &str, username: &str, role: &str, secret: &str, expires_in: u64) -> Result<String, String> { // 定义函数 generate_token
    let exp = std::time::SystemTime::now() // 绑定变量 exp
        .duration_since(std::time::UNIX_EPOCH) // 调用方法 duration_since
        .unwrap() // 提取结果值
        .as_secs() + expires_in; // 调用方法 as_secs
    let claims = TokenClaims { // 绑定变量 claims
        user_id: user_id.to_string(), // 字段/参数 user_id
        username: username.to_string(), // 字段/参数 username
        role: role.to_string(), // 字段/参数 role
        exp, // 传入或列举 exp
    }; // 结束代码块
    jsonwebtoken::encode( // 字段/参数 jsonwebtoken
        &jsonwebtoken::Header::default(), // 执行语句
        &claims, // 执行语句
        &jsonwebtoken::EncodingKey::from_secret(secret.as_bytes()), // 执行语句
    ) // 结束代码块
    .map_err(|e| format!("Token生成失败: {}", e)) // 错误处理与转换
} // 结束代码块

/// 认证应用服务
#[derive(Clone)] // 派生常用特征实现
pub struct AuthApplicationService { // 定义结构体 AuthApplicationService
    user_repo: Arc<dyn UserRepository>,        // 用户仓储（trait object）
    jwt_secret: String,                        // JWT 签名密钥
} // 结束代码块

/// 登录结果
pub struct LoginResult { // 定义结构体 LoginResult
    pub user_id: String, // 字段/参数 user_id
    pub username: String, // 字段/参数 username
    pub real_name: Option<String>, // 字段/参数 real_name
    pub role: String, // 字段/参数 role
    pub token: String, // 字段/参数 token
} // 结束代码块

impl AuthApplicationService { // 实现方法或特征
    /// 构造函数：接受仓储 trait object 和 JWT 密钥（由组合根注入）
    pub fn new(user_repo: Arc<dyn UserRepository>, jwt_secret: String) -> Self { // 定义公开函数 new
        Self { user_repo, jwt_secret } // 构造或分支 Self
    } // 结束代码块

    /// 用户登录
    pub async fn login(&self, username: &str, password: &str) -> Result<LoginResult, ServiceError> { // 定义公开异步函数 login
        let user = self.user_repo.find_by_username(username).await.map_err(ServiceError::from)?; // 绑定变量 user

        let user = match user { // 绑定变量 user
            Some(u) => u, // 构造有值选项
            None => return Err(ServiceError::Unauthorized("用户名或密码错误".to_string())), // 匹配分支处理
        }; // 结束代码块

        if !user.is_active() { // 条件判断
            return Err(ServiceError::Unauthorized("该账号已被禁用".to_string())); // 返回结果
        } // 结束代码块

        if !user.verify_password(password) { // 条件判断
            return Err(ServiceError::Unauthorized("用户名或密码错误".to_string())); // 返回结果
        } // 结束代码块

        let token = generate_token(user.user_id(), user.username(), user.role().as_str(), &self.jwt_secret, 86400) // 绑定变量 token
            .map_err(|e| ServiceError::Database(e))?; // 错误处理与转换

        let user_id = user.user_id().to_string(); // 绑定变量 user_id
        let real_name = user.real_name().clone(); // 绑定变量 real_name
        let role = user.role().to_string(); // 绑定变量 role
        let username_val = user.username().to_string(); // 绑定变量 username_val

        self.user_repo.update_token(&user_id, &token).await.map_err(ServiceError::from)?; // 错误向上传播

        Ok(LoginResult { // 返回成功结果
            user_id, // 传入或列举 user_id
            username: username_val, // 字段/参数 username
            real_name, // 传入或列举 real_name
            role, // 传入或列举 role
            token, // 传入或列举 token
        }) // 结束代码块
    } // 结束代码块

    /// 获取 JWT 密钥
    pub fn jwt_secret(&self) -> &str { // 定义公开函数 jwt_secret
        &self.jwt_secret // 执行语句
    } // 结束代码块

    /// 内置管理员登录（硬编码管理员账号，绕过数据库验证）
    pub fn admin_login(&self) -> Result<LoginResult, ServiceError> { // 定义公开函数 admin_login
        let token = generate_token("admin001", "admin", "超级管理员", &self.jwt_secret, 86400) // 绑定变量 token
            .map_err(|e| ServiceError::Database(e))?; // 错误处理与转换

        Ok(LoginResult { // 返回成功结果
            user_id: "admin001".to_string(), // 字段/参数 user_id
            username: "admin".to_string(), // 字段/参数 username
            real_name: Some("系统管理员".to_string()), // 字段/参数 real_name
            role: "超级管理员".to_string(), // 字段/参数 role
            token, // 传入或列举 token
        }) // 结束代码块
    } // 结束代码块

    /// 用户登出
    pub async fn logout(&self, user_id: &str) -> Result<(), ServiceError> { // 定义公开异步函数 logout
        if user_id == "admin001" { // 条件判断
            return Ok(()); // 返回结果
        } // 结束代码块
        self.user_repo.update_token(user_id, "999").await.map_err(ServiceError::from)?; // 错误向上传播
        Ok(()) // 返回成功结果
    } // 结束代码块
} // 结束代码块
