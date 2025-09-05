// Session management for real-time collaboration

use super::*;
use anyhow::Result;
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::RwLock;

/// WebSocket连接抽象
pub trait WebSocketConnection: Send + Sync {
    fn send(&self, message: WsMessage) -> Result<()>;
    fn close(&self) -> Result<()>;
}

/// 会话管理器 - 处理实时连接和状态
pub struct SessionManager {
    spaces_root: PathBuf,
    /// 活跃的WebSocket连接
    connections: Arc<RwLock<HashMap<String, Box<dyn WebSocketConnection>>>>,
    /// 用户ID到空间域名的映射
    user_space_map: Arc<RwLock<HashMap<String, String>>>,
}

impl SessionManager {
    pub fn new(spaces_root: PathBuf) -> Self {
        SessionManager {
            spaces_root,
            connections: Arc::new(RwLock::new(HashMap::new())),
            user_space_map: Arc::new(RwLock::new(HashMap::new())),
        }
    }
    
    /// 用户WebSocket连接
    pub async fn connect_user(
        &self, 
        space_domain: &str, 
        user_id: &str, 
        connection: Box<dyn WebSocketConnection>
    ) -> Result<()> {
        // 存储连接
        {
            let mut connections = self.connections.write().await;
            connections.insert(user_id.to_string(), connection);
        }
        
        // 存储用户-空间映射
        {
            let mut user_space_map = self.user_space_map.write().await;
            user_space_map.insert(user_id.to_string(), space_domain.to_string());
        }
        
        // 更新用户会话的WebSocket ID
        let space_path = self.spaces_root.join(space_domain);
        if let Ok(mut session) = self.read_user_session(&space_path, user_id) {
            session.last_seen = Utc::now();
            session.session_info.websocket_id = Some(user_id.to_string());
            let _ = self.write_user_session(&space_path, &session);
        }
        
        // 更新在线用户心跳
        self.update_user_ping(&space_path, user_id).await?;
        
        // 广播用户上线消息
        self.broadcast_to_space(space_domain, WsMessage::UserJoined {
            user_id: user_id.to_string(),
            nickname: self.get_user_nickname(&space_path, user_id)?,
            avatar: self.get_user_avatar(&space_path, user_id)?,
        }).await?;
        
        info!("User {} connected to space {}", user_id, space_domain);
        Ok(())
    }
    
    /// 用户断开连接
    pub async fn disconnect_user(&self, user_id: &str) -> Result<()> {
        // 获取用户所在的空间
        let space_domain = {
            let user_space_map = self.user_space_map.read().await;
            user_space_map.get(user_id).cloned()
        };
        
        if let Some(space_domain) = space_domain {
            // 广播用户离线消息
            self.broadcast_to_space(&space_domain, WsMessage::UserLeft {
                user_id: user_id.to_string(),
                nickname: self.get_user_nickname(&self.spaces_root.join(&space_domain), user_id)
                    .unwrap_or_else(|_| "Unknown".to_string()),
            }).await?;
            
            // 从在线用户列表移除
            let space_path = self.spaces_root.join(&space_domain);
            self.remove_active_user(&space_path, user_id).await?;
            
            info!("User {} disconnected from space {}", user_id, space_domain);
        }
        
        // 移除连接和映射
        {
            let mut connections = self.connections.write().await;
            connections.remove(user_id);
        }
        {
            let mut user_space_map = self.user_space_map.write().await;
            user_space_map.remove(user_id);
        }
        
        Ok(())
    }
    
    /// 处理用户心跳
    pub async fn handle_user_ping(&self, user_id: &str) -> Result<()> {
        let user_space_map = self.user_space_map.read().await;
        if let Some(space_domain) = user_space_map.get(user_id) {
            let space_path = self.spaces_root.join(space_domain);
            self.update_user_ping(&space_path, user_id).await?;
        }
        Ok(())
    }
    
    /// 广播消息到空间内所有用户
    pub async fn broadcast_to_space(&self, space_domain: &str, message: WsMessage) -> Result<()> {
        // 获取空间内的活跃用户
        let space_path = self.spaces_root.join(space_domain);
        let active_users = self.get_active_users(&space_path)?;
        
        let connections = self.connections.read().await;
        for user in active_users.users {
            if let Some(connection) = connections.get(&user.user_id) {
                if let Err(e) = connection.send(message.clone()) {
                    warn!("Failed to send message to user {}: {}", user.user_id, e);
                }
            }
        }
        
        Ok(())
    }
    
    /// 发送消息给特定用户
    pub async fn send_to_user(&self, user_id: &str, message: WsMessage) -> Result<()> {
        let connections = self.connections.read().await;
        if let Some(connection) = connections.get(user_id) {
            connection.send(message)?;
        } else {
            return Err(anyhow::anyhow!("User {} not connected", user_id));
        }
        Ok(())
    }
    
    /// 获取空间内的在线用户数
    pub async fn get_online_user_count(&self, space_domain: &str) -> Result<usize> {
        let space_path = self.spaces_root.join(space_domain);
        let active_users = self.get_active_users(&space_path)?;
        Ok(active_users.users.len())
    }
    
    // ================================
    // 私有辅助方法
    // ================================
    
    fn read_user_session(&self, space_path: &Path, user_id: &str) -> Result<UserSession> {
        let session_path = space_path.join("sessions").join(format!("{}.json", user_id));
        let content = std::fs::read_to_string(session_path)?;
        let session: UserSession = serde_json::from_str(&content)?;
        Ok(session)
    }
    
    fn write_user_session(&self, space_path: &Path, session: &UserSession) -> Result<()> {
        let session_path = space_path.join("sessions").join(format!("{}.json", session.user_id));
        let content = serde_json::to_string_pretty(session)?;
        std::fs::write(session_path, content)?;
        Ok(())
    }
    
    fn get_active_users(&self, space_path: &Path) -> Result<ActiveUsers> {
        let active_users_path = space_path.join("sessions").join(".active_users");
        
        if !active_users_path.exists() {
            return Ok(ActiveUsers {
                users: Vec::new(),
                updated_at: Utc::now(),
            });
        }
        
        let content = std::fs::read_to_string(active_users_path)?;
        let active_users: ActiveUsers = serde_json::from_str(&content)?;
        Ok(active_users)
    }
    
    fn write_active_users(&self, space_path: &Path, active_users: &ActiveUsers) -> Result<()> {
        let active_users_path = space_path.join("sessions").join(".active_users");
        let content = serde_json::to_string_pretty(active_users)?;
        std::fs::write(active_users_path, content)?;
        Ok(())
    }
    
    async fn update_user_ping(&self, space_path: &Path, user_id: &str) -> Result<()> {
        let mut active_users = self.get_active_users(space_path)?;
        
        // 更新用户的心跳时间
        for user in &mut active_users.users {
            if user.user_id == user_id {
                user.last_ping = Utc::now();
                break;
            }
        }
        
        active_users.updated_at = Utc::now();
        self.write_active_users(space_path, &active_users)?;
        
        Ok(())
    }
    
    async fn remove_active_user(&self, space_path: &Path, user_id: &str) -> Result<()> {
        let mut active_users = self.get_active_users(space_path)?;
        active_users.users.retain(|u| u.user_id != user_id);
        active_users.updated_at = Utc::now();
        self.write_active_users(space_path, &active_users)?;
        Ok(())
    }
    
    fn get_user_nickname(&self, space_path: &Path, user_id: &str) -> Result<String> {
        let session = self.read_user_session(space_path, user_id)?;
        Ok(session.nickname)
    }
    
    fn get_user_avatar(&self, space_path: &Path, user_id: &str) -> Result<Avatar> {
        let session = self.read_user_session(space_path, user_id)?;
        Ok(session.avatar)
    }
}