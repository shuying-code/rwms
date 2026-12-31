use serde::Deserialize; // 引入模块 serde::Deserialize

/// 登录请求参数
#[derive(Debug, Deserialize)] // 派生常用特征实现
pub struct LoginRequest { // 定义结构体 LoginRequest
    pub username: String, // 字段/参数 username
    pub password: String, // 字段/参数 password
} // 结束代码块
