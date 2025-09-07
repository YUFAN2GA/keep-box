# Keep Box 后端API文档

**版本号**: v0.1.0-alpha  
**发布日期**: 2025-09-07  
**架构**: 文件系统 + WebSocket 实时协作  

## 📋 版本概述

Keep Box v0.1.0-alpha 是第一个可用的协作空间系统版本，实现了基于文件系统的零数据库架构，支持实时WebSocket通信和临时协作空间管理。

### 🎯 核心特性
- **零门槛访问**: 无需注册，一键创建协作空间
- **文件系统存储**: 每个空间独立目录，JSON/TOML配置
- **WebSocket实时通信**: 支持实时消息和状态同步
- **临时空间管理**: 自动过期清理，支持自定义域名
- **多用户协作**: 用户会话管理，头像和权限系统

## 🚀 已测试功能列表

### ✅ 空间管理 API

#### 1. 健康检查
```http
GET /spaces/health
```
**状态**: ✅ 测试通过  
**功能**: 服务状态检查  
**响应示例**:
```json
{
  "status": "ok",
  "service": "keep-box-spaces"
}
```

#### 2. 创建空间
```http
POST /spaces/create
Content-Type: application/json

{
  "duration_days": 7,
  "domain": "optional-custom-domain",
  "password": "optional-password",
  "max_users": 10
}
```
**状态**: ✅ 测试通过  
**功能**: 创建新的协作空间，支持自定义域名和参数  
**测试结果**:
- 自动生成随机域名: `4fe1hx23rl` 
- 7天有效期正确设置
- 文件系统目录结构自动创建
- TOML配置文件正确生成

**响应示例**:
```json
{
  "domain": "4fe1hx23rl",
  "full_url": "http://127.0.0.1:8000/4fe1hx23rl",
  "expires_at": "2025-09-14T02:36:46.052557Z",
  "price": 0.0,
  "payment_url": null
}
```

#### 3. 获取空间信息
```http
GET /spaces/{domain}/info
```
**状态**: ✅ 测试通过  
**功能**: 获取空间详细信息和统计数据  
**测试结果**:
- 正确返回空间配置信息
- 实时统计数据更新
- 活跃用户列表管理

**响应示例**:
```json
{
  "domain": "4fe1hx23rl",
  "created_at": "2025-09-07T02:36:46.052603Z",
  "expires_at": "2025-09-14T02:36:46.052557Z",
  "active_users": [],
  "stats": {
    "total_users": 0,
    "total_messages": 0,
    "total_files": 0,
    "storage_used": 0,
    "last_active": "2025-09-07T02:36:46.053350Z"
  }
}
```

#### 4. 加入空间
```http
POST /spaces/{domain}/join
Content-Type: application/json

{
  "nickname": "用户昵称",
  "password": "optional-password"
}
```
**状态**: ✅ 测试通过  
**功能**: 用户加入协作空间，创建用户会话  
**测试结果**:
- 自动生成唯一用户ID
- 随机头像分配 (🦔 + #00BCD4)
- 默认权限正确设置
- 用户会话文件正确保存

**响应示例**:
```json
{
  "user_id": "user_889ebfd66e044d84bb5726a4ae28e19c",
  "space_domain": "4fe1hx23rl", 
  "nickname": "测试用户",
  "avatar": {
    "color": "#00BCD4",
    "emoji": "🦔"
  },
  "permissions": [
    "chat",
    "whiteboard", 
    "file_upload"
  ]
}
```

### ✅ WebSocket 实时通信

#### 5. WebSocket 连接
```http
GET /ws/{domain}
Upgrade: websocket
Connection: Upgrade
Sec-WebSocket-Key: x3JJHMbDL1EzLkh9GBhXDw==
Sec-WebSocket-Version: 13
```
**状态**: ✅ 测试通过  
**功能**: 建立WebSocket实时连接  
**测试结果**:
- HTTP 101 协议升级成功
- 用户ID自动分配
- 连接生命周期正确管理
- 心跳机制正常工作

**连接生命周期日志**:
```
INFO WebSocket connection started for user user_5fa1b4cb464c4d2998812cf05af31064 in space 4fe1hx23rl
INFO WebSocket connection stopped for user user_5fa1b4cb464c4d2998812cf05af31064 in space 4fe1hx23rl  
```

### ✅ 文件系统架构

#### 6. 自动目录结构创建
**状态**: ✅ 测试通过  
**功能**: 每个空间自动创建独立的文件系统结构  

**目录结构**:
```
upload/spaces/
├── .global/                    # 全局配置
└── {domain}/                   # 空间目录
    ├── space.toml             # 空间配置
    ├── stats.json             # 统计数据  
    ├── sessions/              # 用户会话
    │   ├── user_xxx.json     # 用户会话文件
    │   └── .active_users     # 活跃用户列表
    ├── chat/                  # 聊天记录
    ├── files/                 # 文件存储
    └── whiteboard/           # 白板数据
```

#### 7. 配置文件管理
**状态**: ✅ 测试通过  
**功能**: TOML/JSON配置文件的创建和管理

**space.toml 示例**:
```toml
domain = "4fe1hx23rl"
space_type = "Free"
created_at = "2025-09-07T02:36:46.052603Z"
expires_at = "2025-09-14T02:36:46.052557Z"
max_users = 5
storage_limit = 104857600
owner_token = "owner_193b6449c3294c819a6757d480fa0d46"
```

**用户会话JSON示例**:
```json
{
  "user_id": "user_889ebfd66e044d84bb5726a4ae28e19c",
  "nickname": "测试用户",
  "joined_at": "2025-09-07T02:37:02.234268Z",
  "last_seen": "2025-09-07T02:37:02.234268Z",
  "permissions": ["chat", "whiteboard", "file_upload"],
  "avatar": {
    "color": "#00BCD4", 
    "emoji": "🦔"
  },
  "session_info": {
    "ip_address": "unknown",
    "user_agent": "unknown", 
    "websocket_id": null
  }
}
```

## 🔧 技术栈

- **后端框架**: Rust + Actix Web 4.11.0
- **实时通信**: Actix WebSocket Actors + tokio
- **数据存储**: 文件系统 (JSON/TOML)
- **序列化**: serde + serde_json
- **时间处理**: chrono 0.4.26
- **UUID生成**: uuid 1.4.1
- **错误处理**: anyhow + thiserror

## 🗂️ API路由汇总

| 方法 | 路径 | 功能 | 状态 |
|------|------|------|------|
| GET | `/spaces/health` | 健康检查 | ✅ |
| POST | `/spaces/create` | 创建空间 | ✅ |  
| GET | `/spaces/{domain}/info` | 空间信息 | ✅ |
| POST | `/spaces/{domain}/join` | 加入空间 | ✅ |
| POST | `/spaces/{domain}/leave/{user_id}` | 离开空间 | ⏳ |
| GET | `/ws/{domain}` | WebSocket连接 | ✅ |

## 🛠️ 开发和测试命令

### 启动服务器
```bash
cargo run
# 服务器运行在 http://127.0.0.1:8000
```

### API测试示例
```bash
# 创建空间
curl -X POST http://127.0.0.1:8000/spaces/create \
  -H "Content-Type: application/json" \
  -d '{"duration_days": 7}' | jq .

# 加入空间  
curl -X POST http://127.0.0.1:8000/spaces/{domain}/join \
  -H "Content-Type: application/json" \
  -d '{"nickname": "测试用户"}' | jq .

# 获取空间信息
curl http://127.0.0.1:8000/spaces/{domain}/info | jq .
```

### WebSocket测试
```bash
# 使用curl测试WebSocket连接
curl -i -N -H "Connection: Upgrade" -H "Upgrade: websocket" \
  -H "Sec-WebSocket-Version: 13" -H "Sec-WebSocket-Key: x3JJHMbDL1EzLkh9GBhXDw==" \
  http://127.0.0.1:8000/ws/{domain}
```

## 📊 性能特性

- **并发处理**: Actix 多worker异步架构
- **内存效率**: 基于文件系统，无数据库开销  
- **扩展性**: 每个空间独立目录，水平扩展友好
- **可靠性**: 文件系统持久化，数据不依赖外部服务

## 🔜 下一版本规划 (v0.2.0)

- [ ] 实时聊天消息处理
- [ ] 协作白板功能
- [ ] 文件上传和共享
- [ ] 前端UI组件集成
- [ ] 用户在线状态管理
- [ ] 消息广播和推送机制

---

**版本**: v0.1.0-alpha  
**测试状态**: 6/6 核心功能通过  
**发布时间**: 2025-09-07  
**下次更新**: v0.2.0 (预计2周内)