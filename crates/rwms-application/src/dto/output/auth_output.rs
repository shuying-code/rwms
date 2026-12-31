use serde::{Deserialize, Serialize}; // 引入模块 serde::

/// 登录成功响应数据
#[derive(Debug, Serialize, Deserialize)] // 派生常用特征实现
pub struct LoginResponse { // 定义结构体 LoginResponse
    pub user_id: String, // 字段/参数 user_id
    pub username: String, // 字段/参数 username
    pub real_name: Option<String>, // 字段/参数 real_name
    pub role: String, // 字段/参数 role
    pub token: String, // 字段/参数 token
} // 结束代码块
