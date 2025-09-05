use super::*;
use crate::config::Config;
use anyhow::{Result, anyhow};
use chrono::{DateTime, Duration, Utc};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs::{self, File, OpenOptions};
use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use tokio::sync::RwLock;
use std::sync::Arc;

/// 创建空间请求
#[derive(Debug, Deserialize)]
pub struct CreateSpaceRequest {
    pub domain: Option<String>,  // None = 免费随机域名
    pub duration_days: u32,
    pub password: Option<String>,
    pub max_users: Option<u32>,
}

/// 加入空间请求
#[derive(Debug, Deserialize)]
pub struct JoinSpaceRequest {
    pub nickname: String,
    pub password: Option<String>,
}

/// 空间响应
#[derive(Debug, Serialize)]
pub struct SpaceResponse {
    pub domain: String,
    pub full_url: String,
    pub expires_at: DateTime<Utc>,
    pub price: f64,
    pub payment_url: Option<String>,
}

/// 用户会话响应
#[derive(Debug, Serialize)]
pub struct SessionResponse {
    pub user_id: String,
    pub space_domain: String,
    pub nickname: String,
    pub avatar: Avatar,
    pub permissions: Vec<String>,
}

/// 空间信息响应
#[derive(Debug, Serialize)]
pub struct SpaceInfoResponse {
    pub domain: String,
    pub created_at: DateTime<Utc>,
    pub expires_at: DateTime<Utc>,
    pub active_users: Vec<ActiveUser>,
    pub stats: SpaceStats,
}

/// 空间统计
#[derive(Debug, Serialize, Deserialize)]
pub struct SpaceStats {
    pub total_users: u64,
    pub total_messages: u64,
    pub total_files: u64,
    pub storage_used: u64,
    pub last_active: DateTime<Utc>,
}

/// 域名注册表
#[derive(Debug, Serialize, Deserialize)]
pub struct DomainRegistry {
    pub domains: HashMap<String, DomainEntry>,
    pub stats: RegistryStats,
}

/// 域名条目
#[derive(Debug, Serialize, Deserialize)]
pub struct DomainEntry {
    pub space_type: SpaceType,
    pub created_at: DateTime<Utc>,
    pub expires_at: DateTime<Utc>,
    pub price: Option<f64>,
    pub payment_id: Option<String>,
}

/// 注册表统计
#[derive(Debug, Serialize, Deserialize)]
pub struct RegistryStats {
    pub total_free_spaces: u64,
    pub total_premium_spaces: u64,
    pub active_spaces: u64,
}

/// 空间管理器
pub struct SpaceManager {
    pub spaces_root: PathBuf,
    pub base_url: String,
    pub domain_registry: Arc<RwLock<DomainRegistry>>,
}

impl SpaceManager {
    pub fn new(spaces_root: PathBuf, base_url: String) -> Result<Self> {
        // 确保目录存在
        fs::create_dir_all(&spaces_root)?;
        fs::create_dir_all(spaces_root.join(".global"))?;
        
        let domain_registry = Arc::new(RwLock::new(
            Self::load_domain_registry(&spaces_root)?
        ));
        
        Ok(SpaceManager {
            spaces_root,
            base_url,
            domain_registry,
        })
    }
    
    /// 创建空间
    pub async fn create_space(&self, request: CreateSpaceRequest) -> Result<SpaceResponse> {
        let domain = match &request.domain {
            Some(custom_domain) => {
                validate_domain(custom_domain)?;
                
                // 检查域名是否已被占用
                let registry = self.domain_registry.read().await;
                if registry.domains.contains_key(custom_domain) {
                    return Err(anyhow!("Domain already taken"));
                }
                drop(registry);
                
                custom_domain.clone()
            }
            None => {
                // 生成随机域名，确保不重复
                loop {
                    let random_domain = generate_random_domain();
                    let registry = self.domain_registry.read().await;
                    if !registry.domains.contains_key(&random_domain) {
                        drop(registry);
                        break random_domain;
                    }
                    drop(registry);
                }
            }
        };
        
        let space_type = if request.domain.is_some() {
            SpaceType::Premium
        } else {
            SpaceType::Free
        };
        
        let expires_at = Utc::now() + Duration::days(request.duration_days as i64);
        let max_users = match space_type {
            SpaceType::Free => request.max_users.unwrap_or(5).min(10),
            SpaceType::Premium => request.max_users.unwrap_or(20).min(100),
        };
        
        let storage_limit = match space_type {
            SpaceType::Free => 100 * 1024 * 1024,    // 100MB
            SpaceType::Premium => 1024 * 1024 * 1024, // 1GB
        };
        
        // 创建空间配置
        let config = SpaceConfig {
            domain: domain.clone(),
            space_type: space_type.clone(),
            created_at: Utc::now(),
            expires_at,
            max_users,
            storage_limit,
            password_hash: request.password.map(|p| self.hash_password(&p)),
            owner_token: generate_owner_token(),
        };
        
        // 创建目录结构
        let space_path = self.spaces_root.join(&domain);
        self.create_space_directories(&space_path)?;
        
        // 写入配置文件
        self.write_space_config(&space_path, &config)?;
        
        // 初始化统计数据
        let stats = SpaceStats {
            total_users: 0,
            total_messages: 0,
            total_files: 0,
            storage_used: 0,
            last_active: Utc::now(),
        };
        self.write_space_stats(&space_path, &stats)?;
        
        // 更新域名注册表
        self.register_domain(&domain, &config).await?;
        
        // 计算价格
        let price = match space_type {
            SpaceType::Free => 0.0,
            SpaceType::Premium => calculate_domain_price(&domain, request.duration_days),
        };
        
        let full_url = format!("{}/{}", self.base_url, domain);
        let payment_url = if price > 0.0 {
            Some(format!("{}/payment/{}", self.base_url, domain))
        } else {
            None
        };
        
        Ok(SpaceResponse {
            domain,
            full_url,
            expires_at,
            price,
            payment_url,
        })
    }
    
    /// 加入空间
    pub async fn join_space(&self, domain: &str, request: JoinSpaceRequest) -> Result<SessionResponse> {
        let space_path = self.spaces_root.join(domain);
        
        if !space_path.exists() {
            return Err(anyhow!("Space not found"));
        }
        
        // 读取空间配置
        let config = self.read_space_config(&space_path)?;
        
        // 检查空间是否过期
        if Utc::now() > config.expires_at {
            return Err(anyhow!("Space has expired"));
        }
        
        // 验证密码
        if let Some(password_hash) = &config.password_hash {
            match &request.password {
                Some(password) => {
                    if !self.verify_password(password, password_hash) {
                        return Err(anyhow!("Invalid password"));
                    }
                }
                None => {
                    return Err(anyhow!("Password required"));
                }
            }
        }
        
        // 检查用户数量限制
        let active_users = self.get_active_users(&space_path)?;
        if active_users.users.len() >= config.max_users as usize {
            return Err(anyhow!("Space is full"));
        }
        
        // 创建用户会话
        let session = UserSession {
            user_id: generate_user_id(),
            nickname: request.nickname.clone(),
            joined_at: Utc::now(),
            last_seen: Utc::now(),
            permissions: vec!["chat".to_string(), "whiteboard".to_string(), "file_upload".to_string()],
            avatar: Avatar::random(),
            session_info: SessionInfo {
                ip_address: "unknown".to_string(), // 将在API层设置
                user_agent: "unknown".to_string(),  // 将在API层设置
                websocket_id: None,
            },
        };
        
        // 保存用户会话
        self.write_user_session(&space_path, &session)?;
        
        // 更新在线用户列表
        self.add_active_user(&space_path, &session).await?;
        
        // 更新空间统计
        self.increment_user_count(&space_path).await?;
        
        Ok(SessionResponse {
            user_id: session.user_id,
            space_domain: domain.to_string(),
            nickname: session.nickname,
            avatar: session.avatar,
            permissions: session.permissions,
        })
    }
    
    /// 获取空间信息
    pub async fn get_space_info(&self, domain: &str) -> Result<SpaceInfoResponse> {
        let space_path = self.spaces_root.join(domain);
        
        if !space_path.exists() {
            return Err(anyhow!("Space not found"));
        }
        
        let config = self.read_space_config(&space_path)?;
        let active_users = self.get_active_users(&space_path)?;
        let stats = self.read_space_stats(&space_path)?;
        
        Ok(SpaceInfoResponse {
            domain: domain.to_string(),
            created_at: config.created_at,
            expires_at: config.expires_at,
            active_users: active_users.users,
            stats,
        })
    }
    
    /// 用户离开空间
    pub async fn leave_space(&self, domain: &str, user_id: &str) -> Result<()> {
        let space_path = self.spaces_root.join(domain);
        
        if !space_path.exists() {
            return Ok(());
        }
        
        // 删除用户会话文件
        let session_path = space_path.join("sessions").join(format!("{}.json", user_id));
        if session_path.exists() {
            fs::remove_file(session_path)?;
        }
        
        // 从在线用户列表移除
        self.remove_active_user(&space_path, user_id).await?;
        
        Ok(())
    }
    
    /// 清理过期空间
    pub async fn cleanup_expired_spaces(&self) -> Result<u64> {
        let mut cleaned_count = 0;
        let now = Utc::now();
        
        let entries = fs::read_dir(&self.spaces_root)?;
        for entry in entries {
            let entry = entry?;
            let path = entry.path();
            
            if !path.is_dir() || path.file_name().unwrap() == ".global" {
                continue;
            }
            
            if let Ok(config) = self.read_space_config(&path) {
                if now > config.expires_at {
                    info!("Cleaning up expired space: {}", config.domain);
                    
                    // 删除空间目录
                    if let Err(e) = fs::remove_dir_all(&path) {
                        warn!("Failed to remove space directory {}: {}", path.display(), e);
                        continue;
                    }
                    
                    // 从注册表移除
                    {
                        let mut registry = self.domain_registry.write().await;
                        registry.domains.remove(&config.domain);
                        registry.stats.active_spaces = registry.stats.active_spaces.saturating_sub(1);
                    }
                    
                    cleaned_count += 1;
                }
            }
        }
        
        if cleaned_count > 0 {
            self.save_domain_registry().await?;
            info!("Cleaned up {} expired spaces", cleaned_count);
        }
        
        Ok(cleaned_count)
    }
    
    // ================================
    // 私有辅助方法
    // ================================
    
    fn create_space_directories(&self, space_path: &Path) -> Result<()> {
        fs::create_dir_all(space_path.join("sessions"))?;
        fs::create_dir_all(space_path.join("files"))?;
        fs::create_dir_all(space_path.join("chat"))?;
        fs::create_dir_all(space_path.join("whiteboard"))?;
        Ok(())
    }
    
    fn write_space_config(&self, space_path: &Path, config: &SpaceConfig) -> Result<()> {
        let config_path = space_path.join("space.toml");
        let content = toml::to_string_pretty(config)?;
        fs::write(config_path, content)?;
        Ok(())
    }
    
    fn read_space_config(&self, space_path: &Path) -> Result<SpaceConfig> {
        let config_path = space_path.join("space.toml");
        let content = fs::read_to_string(config_path)?;
        let config: SpaceConfig = toml::from_str(&content)?;
        Ok(config)
    }
    
    fn write_space_stats(&self, space_path: &Path, stats: &SpaceStats) -> Result<()> {
        let stats_path = space_path.join("stats.json");
        let content = serde_json::to_string_pretty(stats)?;
        fs::write(stats_path, content)?;
        Ok(())
    }
    
    fn read_space_stats(&self, space_path: &Path) -> Result<SpaceStats> {
        let stats_path = space_path.join("stats.json");
        if !stats_path.exists() {
            return Ok(SpaceStats {
                total_users: 0,
                total_messages: 0,
                total_files: 0,
                storage_used: 0,
                last_active: Utc::now(),
            });
        }
        
        let content = fs::read_to_string(stats_path)?;
        let stats: SpaceStats = serde_json::from_str(&content)?;
        Ok(stats)
    }
    
    fn write_user_session(&self, space_path: &Path, session: &UserSession) -> Result<()> {
        let session_path = space_path.join("sessions").join(format!("{}.json", session.user_id));
        let content = serde_json::to_string_pretty(session)?;
        fs::write(session_path, content)?;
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
        
        let content = fs::read_to_string(active_users_path)?;
        let active_users: ActiveUsers = serde_json::from_str(&content)?;
        Ok(active_users)
    }
    
    fn write_active_users(&self, space_path: &Path, active_users: &ActiveUsers) -> Result<()> {
        let active_users_path = space_path.join("sessions").join(".active_users");
        let content = serde_json::to_string_pretty(active_users)?;
        fs::write(active_users_path, content)?;
        Ok(())
    }
    
    async fn add_active_user(&self, space_path: &Path, session: &UserSession) -> Result<()> {
        let mut active_users = self.get_active_users(space_path)?;
        
        // 移除可能已存在的用户记录
        active_users.users.retain(|u| u.user_id != session.user_id);
        
        // 添加新用户
        active_users.users.push(ActiveUser {
            user_id: session.user_id.clone(),
            nickname: session.nickname.clone(),
            last_ping: Utc::now(),
        });
        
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
    
    async fn increment_user_count(&self, space_path: &Path) -> Result<()> {
        let mut stats = self.read_space_stats(space_path)?;
        stats.total_users += 1;
        stats.last_active = Utc::now();
        self.write_space_stats(space_path, &stats)?;
        Ok(())
    }
    
    async fn register_domain(&self, domain: &str, config: &SpaceConfig) -> Result<()> {
        let mut registry = self.domain_registry.write().await;
        
        registry.domains.insert(domain.to_string(), DomainEntry {
            space_type: config.space_type.clone(),
            created_at: config.created_at,
            expires_at: config.expires_at,
            price: match config.space_type {
                SpaceType::Free => None,
                SpaceType::Premium => Some(calculate_domain_price(domain, 
                    (config.expires_at - config.created_at).num_days() as u32)),
            },
            payment_id: None,
        });
        
        match config.space_type {
            SpaceType::Free => registry.stats.total_free_spaces += 1,
            SpaceType::Premium => registry.stats.total_premium_spaces += 1,
        }
        registry.stats.active_spaces += 1;
        
        drop(registry);
        self.save_domain_registry().await?;
        
        Ok(())
    }
    
    fn load_domain_registry(spaces_root: &Path) -> Result<DomainRegistry> {
        let registry_path = spaces_root.join(".global").join("domain_registry.json");
        
        if !registry_path.exists() {
            return Ok(DomainRegistry {
                domains: HashMap::new(),
                stats: RegistryStats {
                    total_free_spaces: 0,
                    total_premium_spaces: 0,
                    active_spaces: 0,
                },
            });
        }
        
        let content = fs::read_to_string(registry_path)?;
        let registry: DomainRegistry = serde_json::from_str(&content)?;
        Ok(registry)
    }
    
    async fn save_domain_registry(&self) -> Result<()> {
        let registry = self.domain_registry.read().await;
        let registry_path = self.spaces_root.join(".global").join("domain_registry.json");
        let content = serde_json::to_string_pretty(&*registry)?;
        fs::write(registry_path, content)?;
        Ok(())
    }
    
    fn hash_password(&self, password: &str) -> String {
        use sha2::{Sha256, Digest};
        let mut hasher = Sha256::new();
        hasher.update(password.as_bytes());
        format!("{:x}", hasher.finalize())
    }
    
    fn verify_password(&self, password: &str, hash: &str) -> bool {
        self.hash_password(password) == hash
    }
}