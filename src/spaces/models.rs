// Additional model types and utilities for spaces module

use serde::{Deserialize, Serialize};

/// WebSocket消息类型
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum WsMessage {
    /// 用户加入空间
    UserJoined {
        user_id: String,
        nickname: String,
        avatar: super::Avatar,
    },
    
    /// 用户离开空间
    UserLeft {
        user_id: String,
        nickname: String,
    },
    
    /// 聊天消息
    ChatMessage {
        user_id: String,
        nickname: String,
        content: String,
        timestamp: chrono::DateTime<chrono::Utc>,
    },
    
    /// 文件分享
    FileShare {
        user_id: String,
        nickname: String,
        file_name: String,
        file_size: u64,
        file_url: String,
        timestamp: chrono::DateTime<chrono::Utc>,
    },
    
    /// 白板笔画事件
    WhiteboardStroke {
        user_id: String,
        stroke_data: super::StrokeData,
    },
    
    /// 用户状态更新 (心跳)
    UserPing {
        user_id: String,
        timestamp: chrono::DateTime<chrono::Utc>,
    },
    
    /// 心跳响应
    Pong,
    
    /// 错误消息
    Error {
        message: String,
    },
    
    /// 系统消息
    SystemMessage {
        message: String,
        timestamp: chrono::DateTime<chrono::Utc>,
    },
}

/// 空间错误类型
#[derive(Debug, thiserror::Error)]
pub enum SpaceError {
    #[error("Space not found")]
    NotFound,
    
    #[error("Invalid password")]
    InvalidPassword,
    
    #[error("Space is full")]
    SpaceFull,
    
    #[error("Space has expired")]
    Expired,
    
    #[error("Domain already taken")]
    DomainTaken,
    
    #[error("Invalid domain format: {0}")]
    InvalidDomain(String),
    
    #[error("Storage limit exceeded")]
    StorageExceeded,
    
    #[error("Permission denied")]
    PermissionDenied,
    
    #[error("IO error: {0}")]
    IoError(#[from] std::io::Error),
    
    #[error("Serialization error: {0}")]
    SerdeError(#[from] serde_json::Error),
    
    #[error("TOML error: {0}")]
    TomlError(#[from] toml::de::Error),
}