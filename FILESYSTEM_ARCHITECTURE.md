# Keep Box 文件系统架构设计

## 🎯 设计原则

基于第一性原理重新思考产品架构：
- **空间即目录**: 每个协作空间对应一个文件系统目录
- **会话即文件**: 每个用户会话对应一个简单的会话文件
- **数据局部化**: 每个空间的数据完全独立，必要时使用空间级SQLite
- **天然分布式**: 不依赖中心化数据库，可轻松分片

## 📁 目录结构设计

```
spaces/
├── abc123defg456/                     # 免费空间 (随机域名)
│   ├── space.toml                     # 空间配置
│   ├── sessions/                      # 用户会话
│   │   ├── user_1234567890.json      # 用户会话文件
│   │   ├── user_0987654321.json      # 用户会话文件
│   │   └── .active_users             # 当前在线用户索引
│   ├── files/                         # 上传文件 (继承现有)
│   │   ├── document.pdf
│   │   └── image.png
│   ├── chat/                          # 聊天记录
│   │   ├── 2025-01-15.jsonl          # 按日期分割的聊天记录
│   │   └── 2025-01-16.jsonl
│   ├── whiteboard/                    # 白板数据
│   │   ├── canvas.json                # 画布状态
│   │   ├── strokes.jsonl              # 笔画记录 (追加写入)
│   │   └── shapes.json                # 形状和文本
│   └── meta.sqlite                    # 可选：复杂查询用SQLite
│
├── meeting/                           # 付费空间 (自定义域名)
│   ├── space.toml
│   ├── payment.json                   # 支付记录
│   ├── sessions/
│   ├── files/
│   └── ...
│
└── .global/                           # 全局配置
    ├── domain_registry.json           # 域名注册表
    ├── payment_orders.jsonl           # 支付订单流水
    └── cleanup.log                    # 清理日志
```

## 📄 数据文件格式

### 1. 空间配置 (space.toml)
```toml
[space]
domain = "abc123defg456"
created_at = "2025-01-15T10:30:00Z"
expires_at = "2025-01-22T10:30:00Z"
max_users = 5
storage_limit = 104857600  # 100MB

[access]
password_hash = ""  # 空字符串表示无密码
owner_token = "owner_abc123xyz"

[stats]
total_users = 15
total_messages = 234
total_files = 8
last_active = "2025-01-15T15:45:00Z"
```

### 2. 用户会话 (user_1234567890.json)
```json
{
  "user_id": "user_1234567890",
  "nickname": "Alice",
  "joined_at": "2025-01-15T14:30:00Z",
  "last_seen": "2025-01-15T15:45:00Z",
  "permissions": ["chat", "whiteboard", "file_upload"],
  "avatar": {
    "color": "#FF5722",
    "emoji": "🦊"
  },
  "session": {
    "ip_address": "192.168.1.100",
    "user_agent": "Mozilla/5.0...",
    "websocket_id": "ws_conn_abc123"
  }
}
```

### 3. 在线用户索引 (.active_users)
```json
{
  "users": [
    {
      "user_id": "user_1234567890", 
      "nickname": "Alice",
      "last_ping": "2025-01-15T15:45:30Z"
    },
    {
      "user_id": "user_0987654321",
      "nickname": "Bob", 
      "last_ping": "2025-01-15T15:45:25Z"
    }
  ],
  "updated_at": "2025-01-15T15:45:30Z"
}
```

### 4. 聊天记录 (2025-01-15.jsonl)
```jsonl
{"timestamp":"2025-01-15T14:35:00Z","user_id":"user_1234567890","nickname":"Alice","message":"Hello everyone!","type":"text"}
{"timestamp":"2025-01-15T14:35:15Z","user_id":"user_0987654321","nickname":"Bob","message":"Hi Alice!","type":"text"}
{"timestamp":"2025-01-15T14:36:00Z","user_id":"user_1234567890","nickname":"Alice","file_name":"document.pdf","type":"file_share"}
```

### 5. 白板笔画 (strokes.jsonl)
```jsonl
{"timestamp":"2025-01-15T14:40:00Z","user_id":"user_1234567890","tool":"pen","color":"#FF0000","stroke":[{"x":100,"y":150,"p":0.8},{"x":102,"y":155,"p":0.9}]}
{"timestamp":"2025-01-15T14:40:05Z","user_id":"user_0987654321","tool":"eraser","area":{"x":50,"y":50,"w":20,"h":20}}
```

### 6. 域名注册表 (.global/domain_registry.json)
```json
{
  "domains": {
    "abc123defg456": {
      "type": "free",
      "created_at": "2025-01-15T10:30:00Z",
      "expires_at": "2025-01-22T10:30:00Z"
    },
    "meeting": {
      "type": "premium",
      "price": 99.0,
      "duration_days": 30,
      "created_at": "2025-01-15T09:00:00Z",
      "expires_at": "2025-02-14T09:00:00Z",
      "payment_id": "pay_abc123xyz"
    }
  },
  "stats": {
    "total_free_spaces": 1247,
    "total_premium_spaces": 89,
    "active_spaces": 156
  }
}
```

## 🔧 实现架构

### 1. 空间管理器 (SpaceManager)
```rust
pub struct SpaceManager {
    spaces_root: PathBuf,
    cleanup_interval: Duration,
}

impl SpaceManager {
    pub fn create_space(&self, request: CreateSpaceRequest) -> Result<Space> {
        let domain = self.generate_or_validate_domain(request.domain)?;
        let space_path = self.spaces_root.join(&domain);
        
        // 创建目录结构
        fs::create_dir_all(space_path.join("sessions"))?;
        fs::create_dir_all(space_path.join("files"))?;
        fs::create_dir_all(space_path.join("chat"))?;
        fs::create_dir_all(space_path.join("whiteboard"))?;
        
        // 写入空间配置
        let config = SpaceConfig {
            domain: domain.clone(),
            created_at: Utc::now(),
            expires_at: Utc::now() + Duration::days(request.duration_days as i64),
            max_users: request.max_users.unwrap_or(5),
            storage_limit: if request.is_premium() { 1_000_000_000 } else { 100_000_000 },
            password_hash: request.password.map(|p| hash_password(&p)),
            owner_token: generate_owner_token(),
        };
        
        self.write_space_config(&space_path, &config)?;
        self.register_domain(&domain, &config)?;
        
        Ok(Space::from_config(config))
    }
    
    pub fn join_space(&self, domain: &str, request: JoinRequest) -> Result<UserSession> {
        let space_path = self.spaces_root.join(domain);
        if !space_path.exists() {
            return Err(SpaceError::NotFound);
        }
        
        // 验证密码
        let config = self.read_space_config(&space_path)?;
        if !self.verify_password(&config, &request.password)? {
            return Err(SpaceError::InvalidPassword);
        }
        
        // 检查用户数量限制
        let active_users = self.get_active_users(&space_path)?;
        if active_users.len() >= config.max_users as usize {
            return Err(SpaceError::SpaceFull);
        }
        
        // 创建用户会话
        let session = UserSession {
            user_id: generate_user_id(),
            nickname: request.nickname,
            joined_at: Utc::now(),
            last_seen: Utc::now(),
            permissions: vec!["chat".to_string(), "whiteboard".to_string(), "file_upload".to_string()],
            avatar: Avatar::random(),
            session_info: SessionInfo {
                ip_address: request.ip_address,
                user_agent: request.user_agent,
                websocket_id: None,
            },
        };
        
        self.write_user_session(&space_path, &session)?;
        self.update_active_users(&space_path, &session)?;
        
        Ok(session)
    }
}
```

### 2. 实时状态管理 (SessionManager)
```rust
pub struct SessionManager {
    spaces_root: PathBuf,
    websocket_connections: Arc<RwLock<HashMap<String, WebSocketConnection>>>,
}

impl SessionManager {
    pub fn user_connected(&self, space_domain: &str, user_id: &str, ws_conn: WebSocketConnection) {
        // 更新WebSocket连接
        self.websocket_connections.write().unwrap().insert(user_id.to_string(), ws_conn);
        
        // 更新用户会话状态
        let space_path = self.spaces_root.join(space_domain);
        if let Ok(mut session) = self.read_user_session(&space_path, user_id) {
            session.last_seen = Utc::now();
            session.session_info.websocket_id = Some(user_id.to_string());
            let _ = self.write_user_session(&space_path, &session);
        }
        
        // 更新在线用户列表
        let _ = self.update_active_users_ping(&space_path, user_id);
        
        // 广播用户上线消息
        self.broadcast_to_space(space_domain, WsMessage::UserJoined { 
            user_id: user_id.to_string(),
            nickname: session.nickname.clone(),
        });
    }
    
    pub fn broadcast_to_space(&self, space_domain: &str, message: WsMessage) {
        // 获取空间内所有在线用户
        let space_path = self.spaces_root.join(space_domain);
        if let Ok(active_users) = self.get_active_users(&space_path) {
            let connections = self.websocket_connections.read().unwrap();
            
            for user in active_users.users {
                if let Some(conn) = connections.get(&user.user_id) {
                    let _ = conn.send(message.clone());
                }
            }
        }
    }
}
```

### 3. 数据持久化 (DataManager)
```rust
pub struct DataManager {
    space_path: PathBuf,
}

impl DataManager {
    pub fn save_chat_message(&self, message: ChatMessage) -> Result<()> {
        let date = message.timestamp.format("%Y-%m-%d").to_string();
        let chat_file = self.space_path.join("chat").join(format!("{}.jsonl", date));
        
        // 追加写入，避免锁文件
        let mut file = OpenOptions::new()
            .create(true)
            .append(true)
            .open(chat_file)?;
            
        writeln!(file, "{}", serde_json::to_string(&message)?)?;
        file.sync_all()?;
        
        Ok(())
    }
    
    pub fn save_whiteboard_stroke(&self, stroke: WhiteboardStroke) -> Result<()> {
        let strokes_file = self.space_path.join("whiteboard").join("strokes.jsonl");
        
        let mut file = OpenOptions::new()
            .create(true)
            .append(true)
            .open(strokes_file)?;
            
        writeln!(file, "{}", serde_json::to_string(&stroke)?)?;
        file.sync_all()?;
        
        Ok(())
    }
    
    pub fn get_chat_history(&self, date: &str, limit: usize) -> Result<Vec<ChatMessage>> {
        let chat_file = self.space_path.join("chat").join(format!("{}.jsonl", date));
        
        if !chat_file.exists() {
            return Ok(Vec::new());
        }
        
        let file = File::open(chat_file)?;
        let reader = BufReader::new(file);
        
        let messages: Result<Vec<ChatMessage>, _> = reader
            .lines()
            .rev()  // 从最后开始读取
            .take(limit)
            .map(|line| serde_json::from_str(&line?))
            .collect();
            
        Ok(messages?.into_iter().rev().collect())  // 恢复时间顺序
    }
}
```

## ⚡ 性能优势

### 1. 天然分布式
- **无全局锁**: 每个空间完全独立操作
- **水平扩展**: 可以按空间分片到不同服务器
- **故障隔离**: 单个空间问题不影响其他空间

### 2. 高并发友好  
- **追加写入**: 聊天和白板数据使用JSONL追加，避免文件锁
- **读写分离**: 读取历史数据和写入新数据在不同文件
- **缓存友好**: 热点数据（在线用户、最近消息）可以内存缓存

### 3. 运维简单
- **备份容易**: 直接复制目录
- **监控直观**: 文件系统状态一目了然  
- **调试方便**: 可以直接查看JSON文件内容

## 🔄 可选SQLite增强

对于需要复杂查询的场景，每个空间可以有一个SQLite文件：

```rust
// 每个空间的SQLite只存储需要关联查询的数据
pub struct SpaceSQLite {
    conn: Connection,
}

impl SpaceSQLite {
    pub fn new(space_path: &Path) -> Result<Self> {
        let db_path = space_path.join("meta.sqlite");
        let conn = Connection::open(db_path)?;
        
        // 创建必要的表
        conn.execute_batch("
            CREATE TABLE IF NOT EXISTS user_activity (
                user_id TEXT,
                activity_type TEXT,
                timestamp INTEGER,
                data TEXT
            );
            
            CREATE INDEX IF NOT EXISTS idx_activity_time 
            ON user_activity(timestamp);
        ")?;
        
        Ok(SpaceSQLite { conn })
    }
    
    // 只用于复杂统计查询，不存储核心业务数据
    pub fn get_user_activity_stats(&self, user_id: &str) -> Result<ActivityStats> {
        // 复杂的统计查询...
    }
}
```

这种设计完美契合产品特性：简单、快速、可扩展！