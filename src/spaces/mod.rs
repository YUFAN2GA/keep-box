use chrono::{DateTime, Duration, Utc};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use uuid::Uuid;
use anyhow::{Result, anyhow};

pub mod manager;
pub mod session;
pub mod models;

pub use manager::{SpaceManager, CreateSpaceRequest, JoinSpaceRequest};
pub use session::SessionManager;
pub use models::*;

/// 空间类型
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum SpaceType {
    Free,     // 免费空间
    Premium,  // 付费空间
}

/// 空间配置
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SpaceConfig {
    pub domain: String,
    pub space_type: SpaceType,
    pub created_at: DateTime<Utc>,
    pub expires_at: DateTime<Utc>,
    pub max_users: u32,
    pub storage_limit: u64, // bytes
    pub password_hash: Option<String>,
    pub owner_token: String,
}

/// 用户会话
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserSession {
    pub user_id: String,
    pub nickname: String,
    pub joined_at: DateTime<Utc>,
    pub last_seen: DateTime<Utc>,
    pub permissions: Vec<String>,
    pub avatar: Avatar,
    pub session_info: SessionInfo,
}

/// 用户头像信息
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Avatar {
    pub color: String,  // hex color
    pub emoji: String,  // emoji character
}

/// 会话技术信息
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SessionInfo {
    pub ip_address: String,
    pub user_agent: String,
    pub websocket_id: Option<String>,
}

/// 在线用户列表
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ActiveUsers {
    pub users: Vec<ActiveUser>,
    pub updated_at: DateTime<Utc>,
}

/// 在线用户信息
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ActiveUser {
    pub user_id: String,
    pub nickname: String,
    pub last_ping: DateTime<Utc>,
}

/// 聊天消息
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChatMessage {
    pub timestamp: DateTime<Utc>,
    pub user_id: String,
    pub nickname: String,
    pub message_type: MessageType,
    pub content: String,
}

/// 消息类型
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum MessageType {
    Text,
    FileShare,
    System,
}

/// 白板笔画
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WhiteboardStroke {
    pub timestamp: DateTime<Utc>,
    pub user_id: String,
    pub tool: String,     // pen, eraser, etc.
    pub color: String,    // hex color
    pub stroke_data: StrokeData,
}

/// 笔画数据
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StrokeData {
    pub points: Vec<Point>,
}

/// 点坐标
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Point {
    pub x: f64,
    pub y: f64,
    pub pressure: f64,
}

impl Avatar {
    pub fn random() -> Self {
        let colors = ["#FF5722", "#E91E63", "#9C27B0", "#673AB7", "#3F51B5", "#2196F3", "#00BCD4", "#009688", "#4CAF50", "#8BC34A", "#CDDC39", "#FFC107"];
        let emojis = ["🦊", "🐱", "🐶", "🐼", "🦁", "🐸", "🐰", "🐨", "🦔", "🦄", "🐙", "🐧"];
        
        let color_idx = (Uuid::new_v4().as_u128() % colors.len() as u128) as usize;
        let emoji_idx = (Uuid::new_v4().as_u128() % emojis.len() as u128) as usize;
        
        Avatar {
            color: colors[color_idx].to_string(),
            emoji: emojis[emoji_idx].to_string(),
        }
    }
}

/// 生成随机用户ID
pub fn generate_user_id() -> String {
    format!("user_{}", Uuid::new_v4().simple())
}

/// 生成随机域名 (10+ 字符)
pub fn generate_random_domain() -> String {
    let length = 10 + (Uuid::new_v4().as_u128() % 6) as usize; // 10-15 字符
    
    // 使用简单的字符生成而不是rand的distributions
    let chars = "abcdefghijklmnopqrstuvwxyz0123456789";
    let mut result = String::with_capacity(length);
    
    for i in 0..length {
        let char_index = ((Uuid::new_v4().as_u128() + i as u128) % chars.len() as u128) as usize;
        result.push(chars.chars().nth(char_index).unwrap());
    }
    
    result
}

/// 生成owner令牌
pub fn generate_owner_token() -> String {
    format!("owner_{}", Uuid::new_v4().simple())
}

/// 验证域名格式
pub fn validate_domain(domain: &str) -> Result<()> {
    if domain.len() < 3 {
        return Err(anyhow!("Domain too short (minimum 3 characters)"));
    }
    
    if domain.len() > 20 {
        return Err(anyhow!("Domain too long (maximum 20 characters)"));
    }
    
    if !domain.chars().all(|c| c.is_alphanumeric()) {
        return Err(anyhow!("Domain contains invalid characters (only alphanumeric allowed)"));
    }
    
    Ok(())
}

/// 计算域名价格
pub fn calculate_domain_price(domain: &str, days: u32) -> f64 {
    let base_price = match domain.len() {
        3 => 199.0,
        4 => 99.0,
        5 => 49.0,
        _ => 19.0,
    };
    
    base_price * days as f64
}