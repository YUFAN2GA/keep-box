# Keep Box 技术实现路径

## 🎯 从文件分享到即时协作空间的演进路径

基于现有的 Keep Box (Rustypaste + React) 架构，渐进式扩展为即时协作空间平台。

## 📋 技术架构演进策略

### 阶段 1: 基础设施扩展 (1-2周)

#### 1.1 数据库层扩展
```rust
// 在现有 SQLite 基础上扩展表结构
// src/database/mod.rs

pub struct Space {
    pub id: String,
    pub domain: String, 
    pub password_hash: Option<String>,
    pub owner_token: String,
    pub created_at: DateTime<Utc>,
    pub expires_at: DateTime<Utc>,
    pub max_users: i32,
    pub storage_limit: i64,
    pub is_premium: bool,
}

pub struct UserSession {
    pub id: String,
    pub space_id: String,
    pub nickname: String,
    pub user_token: String,
    pub joined_at: DateTime<Utc>,
    pub last_seen: DateTime<Utc>,
}
```

#### 1.2 API 路由扩展
```rust
// src/api/spaces.rs - 新增空间管理 API

#[post("/api/spaces/create")]
async fn create_space(req: CreateSpaceRequest) -> Result<SpaceResponse>;

#[post("/api/spaces/{domain}/join")]  
async fn join_space(path: Path<String>, req: JoinRequest) -> Result<SessionResponse>;

#[get("/api/spaces/{domain}/info")]
async fn get_space_info(path: Path<String>) -> Result<SpaceInfo>;

#[delete("/api/spaces/{domain}")]
async fn delete_space(path: Path<String>, auth: AuthHeader) -> Result<()>;
```

#### 1.3 WebSocket 实时通信基础
```rust
// src/websocket/mod.rs - 基于 actix-web-actors

use actix::{Actor, StreamHandler};
use actix_web_actors::ws;

pub struct WsSession {
    pub user_id: String,
    pub space_id: String,
    pub addr: Recipient<WsMessage>,
}

impl Actor for WsSession {
    type Context = ws::WebsocketContext<Self>;
}

// 消息类型定义
#[derive(Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum WsMessage {
    UserJoined { user_id: String, nickname: String },
    UserLeft { user_id: String },
    ChatMessage { user_id: String, content: String },
    DrawingEvent { user_id: String, data: DrawingData },
    AvatarUpdate { user_id: String, position: Vector3 },
}
```

### 阶段 2: 前端架构重构 (2-3周)

#### 2.1 项目结构调整
```
frontend/
├── src/
│   ├── components/
│   │   ├── Space/              # 空间相关组件
│   │   │   ├── SpaceCreator.tsx
│   │   │   ├── SpaceJoiner.tsx  
│   │   │   └── SpaceInfo.tsx
│   │   ├── Collaboration/      # 协作功能组件
│   │   │   ├── Whiteboard/
│   │   │   ├── VideoChat/
│   │   │   ├── FileSharing/
│   │   │   └── TextChat/
│   │   └── Avatar/             # 3D人偶系统
│   │       ├── AvatarRenderer.tsx
│   │       ├── AvatarControls.tsx
│   │       └── AvatarManager.tsx
│   ├── hooks/                  # 自定义Hooks
│   │   ├── useWebSocket.ts
│   │   ├── useWebRTC.ts
│   │   ├── useWhiteboard.ts
│   │   └── useSpaceState.ts
│   ├── stores/                 # 状态管理
│   │   ├── spaceStore.ts
│   │   ├── userStore.ts
│   │   └── collaborationStore.ts
│   └── utils/
│       ├── webrtc.ts
│       ├── websocket.ts
│       └── drawing.ts
```

#### 2.2 状态管理架构 (Zustand)
```typescript
// src/stores/spaceStore.ts
interface SpaceState {
  currentSpace: Space | null;
  users: User[];
  isConnected: boolean;
  
  // Actions
  createSpace: (config: SpaceConfig) => Promise<void>;
  joinSpace: (domain: string, password?: string) => Promise<void>;
  leaveSpace: () => void;
  updateUserList: (users: User[]) => void;
}

export const useSpaceStore = create<SpaceState>((set, get) => ({
  // Implementation
}));
```

#### 2.3 WebSocket 封装
```typescript
// src/hooks/useWebSocket.ts
export const useWebSocket = (spaceId: string) => {
  const [socket, setSocket] = useState<WebSocket | null>(null);
  const [connected, setConnected] = useState(false);
  
  useEffect(() => {
    const ws = new WebSocket(`wss://${window.location.host}/ws/${spaceId}`);
    
    ws.onopen = () => setConnected(true);
    ws.onmessage = (event) => handleMessage(JSON.parse(event.data));
    ws.onclose = () => setConnected(false);
    
    setSocket(ws);
    return () => ws.close();
  }, [spaceId]);

  const sendMessage = useCallback((message: WsMessage) => {
    if (socket && connected) {
      socket.send(JSON.stringify(message));
    }
  }, [socket, connected]);

  return { connected, sendMessage };
};
```

### 阶段 3: 白板协作功能 (2周)

#### 3.1 Canvas 绘画引擎
```typescript
// src/components/Collaboration/Whiteboard/DrawingEngine.ts
export class DrawingEngine {
  private canvas: HTMLCanvasElement;
  private ctx: CanvasRenderingContext2D;
  private isDrawing = false;
  private tool: DrawingTool = 'pen';
  
  constructor(canvas: HTMLCanvasElement) {
    this.canvas = canvas;
    this.ctx = canvas.getContext('2d')!;
    this.setupEventListeners();
  }
  
  private handleMouseDown = (e: MouseEvent) => {
    this.isDrawing = true;
    const rect = this.canvas.getBoundingClientRect();
    const point = {
      x: e.clientX - rect.left,
      y: e.clientY - rect.top,
      pressure: 1,
      timestamp: Date.now()
    };
    
    // 广播绘画事件
    this.onDrawingEvent?.({
      type: 'start',
      tool: this.tool,
      point,
    });
  };
  
  public onDrawingEvent?: (event: DrawingEvent) => void;
}
```

#### 3.2 实时同步机制
```typescript
// src/hooks/useWhiteboard.ts  
export const useWhiteboard = (spaceId: string) => {
  const { sendMessage } = useWebSocket(spaceId);
  const [drawingEvents, setDrawingEvents] = useState<DrawingEvent[]>([]);
  
  const broadcastDrawing = useCallback((event: DrawingEvent) => {
    sendMessage({
      type: 'drawing_event',
      user_id: userId,
      data: event
    });
    
    // 本地立即更新
    setDrawingEvents(prev => [...prev, event]);
  }, [sendMessage, userId]);
  
  const handleRemoteDrawing = useCallback((event: DrawingEvent, userId: string) => {
    if (userId !== currentUserId) {
      setDrawingEvents(prev => [...prev, { ...event, userId }]);
    }
  }, [currentUserId]);
  
  return { drawingEvents, broadcastDrawing, handleRemoteDrawing };
};
```

### 阶段 4: WebRTC 视频聊天 (3周)

#### 4.1 WebRTC 封装
```typescript
// src/utils/webrtc.ts
export class WebRTCManager {
  private localStream: MediaStream | null = null;
  private peerConnections: Map<string, RTCPeerConnection> = new Map();
  private configuration: RTCConfiguration = {
    iceServers: [
      { urls: 'stun:stun.l.google.com:19302' }
    ]
  };
  
  async initLocalStream(): Promise<MediaStream> {
    this.localStream = await navigator.mediaDevices.getUserMedia({
      video: { width: 1280, height: 720 },
      audio: { echoCancellation: true, noiseSuppression: true }
    });
    return this.localStream;
  }
  
  async createPeerConnection(userId: string): Promise<RTCPeerConnection> {
    const pc = new RTCPeerConnection(this.configuration);
    
    // 添加本地流
    if (this.localStream) {
      this.localStream.getTracks().forEach(track => {
        pc.addTrack(track, this.localStream!);
      });
    }
    
    // ICE候选处理
    pc.onicecandidate = (event) => {
      if (event.candidate) {
        this.onIceCandidate?.(userId, event.candidate);
      }
    };
    
    // 远程流处理  
    pc.ontrack = (event) => {
      this.onRemoteStream?.(userId, event.streams[0]);
    };
    
    this.peerConnections.set(userId, pc);
    return pc;
  }
  
  public onIceCandidate?: (userId: string, candidate: RTCIceCandidate) => void;
  public onRemoteStream?: (userId: string, stream: MediaStream) => void;
}
```

#### 4.2 信令服务器集成
```rust
// src/websocket/signaling.rs
#[derive(Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum SignalingMessage {
    Offer { 
        from: String, 
        to: String, 
        sdp: String 
    },
    Answer { 
        from: String, 
        to: String, 
        sdp: String 
    },
    IceCandidate { 
        from: String, 
        to: String, 
        candidate: String 
    },
}

impl WsSession {
    fn handle_signaling(&mut self, msg: SignalingMessage, ctx: &mut ws::WebsocketContext<Self>) {
        match msg {
            SignalingMessage::Offer { from, to, sdp } => {
                // 转发offer给目标用户
                if let Some(target_session) = self.get_user_session(&to) {
                    target_session.addr.try_send(WsMessage::Signaling(msg)).ok();
                }
            }
            // 类似处理 Answer 和 IceCandidate
            _ => {}
        }
    }
}
```

### 阶段 5: 3D人偶系统 (3-4周)

#### 5.1 Three.js 集成
```typescript
// src/components/Avatar/AvatarRenderer.tsx
import { Canvas, useFrame, useThree } from '@react-three/fiber';
import { useGLTF, PerspectiveCamera } from '@react-three/drei';

export const AvatarScene: React.FC = () => {
  return (
    <Canvas>
      <PerspectiveCamera makeDefault position={[0, 5, 10]} />
      <ambientLight intensity={0.4} />
      <directionalLight position={[5, 5, 5]} intensity={0.6} />
      
      <AvatarManager />
      <Environment />
    </Canvas>
  );
};

const AvatarManager: React.FC = () => {
  const { users } = useSpaceStore();
  
  return (
    <>
      {users.map(user => (
        <Avatar
          key={user.id}
          userId={user.id}
          position={user.position}
          rotation={user.rotation}
          animation={user.animation}
          faceTexture={user.faceTexture}
        />
      ))}
    </>
  );
};
```

#### 5.2 人脸检测与合成
```typescript
// src/utils/faceDetection.ts
import { FaceDetection } from '@mediapipe/face_detection';

export class FaceProcessor {
  private faceDetection: FaceDetection;
  private canvas: HTMLCanvasElement;
  
  constructor() {
    this.faceDetection = new FaceDetection({
      locateFile: (file) => `https://cdn.jsdelivr.net/npm/@mediapipe/face_detection/${file}`
    });
    
    this.faceDetection.setOptions({
      model: 'short',
      minDetectionConfidence: 0.5,
    });
    
    this.faceDetection.onResults(this.onResults);
  }
  
  async processVideoFrame(video: HTMLVideoElement): Promise<string | null> {
    await this.faceDetection.send({ image: video });
    return this.extractedFaceTexture;
  }
  
  private onResults = (results: any) => {
    if (results.detections.length > 0) {
      const detection = results.detections[0];
      // 提取人脸区域并生成纹理
      this.extractedFaceTexture = this.extractFaceTexture(detection);
    }
  };
  
  private extractFaceTexture(detection: any): string {
    // 人脸区域裁剪和处理逻辑
    // 返回 base64 编码的纹理数据
  }
}
```

#### 5.3 人偶控制系统
```typescript
// src/hooks/useAvatarControls.ts
export const useAvatarControls = () => {
  const [position, setPosition] = useState<Vector3>([0, 0, 0]);
  const [animation, setAnimation] = useState<string>('idle');
  const { sendMessage } = useWebSocket();
  
  useEffect(() => {
    const handleKeyDown = (e: KeyboardEvent) => {
      switch (e.key.toLowerCase()) {
        case 'w':
          moveForward();
          break;
        case 's':
          moveBackward();
          break;
        case 'a':
          turnLeft();
          break;
        case 'd':  
          turnRight();
          break;
        case ' ':
          jump();
          break;
        case 'x':
          layDown();
          break;
        case 'c':
          crouch();
          break;
        case 'shift':
          run();
          break;
      }
    };
    
    window.addEventListener('keydown', handleKeyDown);
    return () => window.removeEventListener('keydown', handleKeyDown);
  }, []);
  
  const broadcastAvatarUpdate = useCallback((newPosition: Vector3, newAnimation: string) => {
    sendMessage({
      type: 'avatar_update',
      user_id: userId,
      position: newPosition,
      animation: newAnimation
    });
  }, [sendMessage, userId]);
  
  return { position, animation };
};
```

### 阶段 6: 空间管理与支付 (2-3周)

#### 6.1 域名系统
```rust
// src/api/domains.rs
#[derive(Deserialize)]
pub struct CreateSpaceRequest {
    pub domain: Option<String>,  // None for free random domain
    pub duration_days: u32,
    pub password: Option<String>,
    pub max_users: Option<u32>,
}

#[post("/api/spaces/create")]
pub async fn create_space(
    req: Json<CreateSpaceRequest>
) -> Result<Json<SpaceResponse>, Error> {
    let domain = match req.domain {
        Some(custom) => {
            // 检查域名可用性和定价
            validate_custom_domain(&custom)?;
            custom
        },
        None => generate_random_domain()  // 10+ characters
    };
    
    let pricing = calculate_pricing(&domain, req.duration_days);
    
    // 创建空间记录
    let space = Space::create(SpaceConfig {
        domain,
        expires_at: Utc::now() + Duration::days(req.duration_days as i64),
        password_hash: req.password.map(|p| hash_password(&p)),
        max_users: req.max_users.unwrap_or(5),
        is_premium: req.domain.is_some(),
    }).await?;
    
    Ok(Json(SpaceResponse {
        domain: space.domain,
        expires_at: space.expires_at,
        price: pricing.total,
        payment_url: pricing.payment_url,
    }))
}

fn calculate_pricing(domain: &str, days: u32) -> PricingInfo {
    let base_price = match domain.len() {
        3 => 199.0,
        4 => 99.0, 
        5 => 49.0,
        _ => 19.0,
    };
    
    PricingInfo {
        daily_rate: base_price,
        days,
        total: base_price * days as f64,
        payment_url: generate_payment_url(base_price * days as f64),
    }
}
```

#### 6.2 支付集成 (微信支付/支付宝)
```rust
// src/payments/mod.rs
use reqwest::Client;

pub struct PaymentManager {
    client: Client,
    alipay_config: AlipayConfig,
    wechat_config: WechatConfig,
}

impl PaymentManager {
    pub async fn create_payment(
        &self, 
        order_id: &str, 
        amount: f64, 
        subject: &str
    ) -> Result<PaymentResponse, PaymentError> {
        
        // 支付宝支付链接生成
        let alipay_url = self.create_alipay_url(order_id, amount, subject).await?;
        
        // 微信支付二维码生成
        let wechat_qr = self.create_wechat_qr(order_id, amount, subject).await?;
        
        Ok(PaymentResponse {
            alipay_url,
            wechat_qr_code: wechat_qr,
            order_id: order_id.to_string(),
        })
    }
    
    pub async fn verify_payment(&self, order_id: &str) -> Result<PaymentStatus, PaymentError> {
        // 查询支付状态
        // 更新空间激活状态
    }
}
```

### 阶段 7: 移动端优化与性能调优 (2周)

#### 7.1 响应式设计适配
```typescript
// src/hooks/useResponsive.ts
export const useResponsive = () => {
  const [screenSize, setScreenSize] = useState<'mobile' | 'tablet' | 'desktop'>('desktop');
  
  useEffect(() => {
    const checkScreenSize = () => {
      const width = window.innerWidth;
      if (width < 768) setScreenSize('mobile');
      else if (width < 1024) setScreenSize('tablet'); 
      else setScreenSize('desktop');
    };
    
    checkScreenSize();
    window.addEventListener('resize', checkScreenSize);
    return () => window.removeEventListener('resize', checkScreenSize);
  }, []);
  
  return screenSize;
};

// 移动端特殊处理
const MobileOptimizedSpace: React.FC = () => {
  const screenSize = useResponsive();
  
  if (screenSize === 'mobile') {
    return (
      <div className="mobile-space">
        <TabNavigation />
        <SwipeableViews>
          <VideoPanel />
          <WhiteboardPanel />
          <FilePanel />
          <ChatPanel />
        </SwipeableViews>
      </div>
    );
  }
  
  return <DesktopSpace />;
};
```

#### 7.2 性能优化策略
```typescript
// 虚拟化长列表
import { FixedSizeList as List } from 'react-window';

const FileList: React.FC = () => {
  const { files } = useSpaceStore();
  
  const FileItem = ({ index, style }: { index: number; style: any }) => (
    <div style={style}>
      <FileCard file={files[index]} />
    </div>
  );
  
  return (
    <List
      height={400}
      itemCount={files.length}
      itemSize={80}
    >
      {FileItem}
    </List>
  );
};

// WebGL 性能优化
const OptimizedAvatarScene: React.FC = () => {
  const { gl } = useThree();
  
  useEffect(() => {
    // 移动端降级渲染质量
    if (isMobile()) {
      gl.setPixelRatio(Math.min(window.devicePixelRatio, 2));
      gl.shadowMap.enabled = false;
    }
  }, [gl]);
  
  return <AvatarManager maxAvatars={isMobile() ? 5 : 20} />;
};
```

## 🚀 部署与运维

### Docker 容器化
```dockerfile
# Dockerfile
FROM rust:1.70 AS backend-builder
WORKDIR /app
COPY . .
RUN cargo build --release

FROM node:18 AS frontend-builder  
WORKDIR /app/frontend
COPY frontend/package*.json ./
RUN npm ci
COPY frontend/ .
RUN npm run build

FROM ubuntu:22.04
RUN apt-get update && apt-get install -y \
    nginx \
    ffmpeg \
    && rm -rf /var/lib/apt/lists/*

COPY --from=backend-builder /app/target/release/keep-box /usr/local/bin/
COPY --from=frontend-builder /app/frontend/build /var/www/html/
COPY nginx.conf /etc/nginx/sites-enabled/default

EXPOSE 80 443
CMD ["sh", "-c", "nginx && /usr/local/bin/keep-box"]
```

### Kubernetes 部署
```yaml
# k8s/deployment.yaml
apiVersion: apps/v1
kind: Deployment
metadata:
  name: keep-box
spec:
  replicas: 3
  selector:
    matchLabels:
      app: keep-box
  template:
    metadata:
      labels:
        app: keep-box
    spec:
      containers:
      - name: keep-box
        image: keep-box:latest
        ports:
        - containerPort: 8000
        env:
        - name: REDIS_URL
          value: "redis://redis-service:6379"
        - name: DATABASE_URL
          value: "postgresql://postgres:password@postgres-service:5432/keepbox"
        
---
apiVersion: v1
kind: Service  
metadata:
  name: keep-box-service
spec:
  selector:
    app: keep-box
  ports:
  - port: 80
    targetPort: 8000
  type: LoadBalancer
```

## 📊 监控与分析

### 性能监控
```rust
// src/metrics/mod.rs
use prometheus::{Counter, Histogram, Gauge};

lazy_static! {
    static ref ACTIVE_SPACES: Gauge = Gauge::new("active_spaces", "Number of active spaces").unwrap();
    static ref ACTIVE_USERS: Gauge = Gauge::new("active_users", "Number of active users").unwrap();
    static ref REQUEST_DURATION: Histogram = Histogram::new("request_duration_seconds", "Request duration").unwrap();
    static ref WEBSOCKET_CONNECTIONS: Gauge = Gauge::new("websocket_connections", "WebSocket connections").unwrap();
}

pub fn init_metrics() {
    prometheus::register(Box::new(ACTIVE_SPACES.clone())).unwrap();
    prometheus::register(Box::new(ACTIVE_USERS.clone())).unwrap();
    prometheus::register(Box::new(REQUEST_DURATION.clone())).unwrap();
    prometheus::register(Box::new(WEBSOCKET_CONNECTIONS.clone())).unwrap();
}

// 在相应的处理函数中记录指标
pub fn record_space_created() {
    ACTIVE_SPACES.inc();
}

pub fn record_user_joined() {
    ACTIVE_USERS.inc();
}
```

### 用户行为分析
```typescript
// src/analytics/events.ts
export class AnalyticsManager {
  static track(event: string, properties: Record<string, any>) {
    // 发送到后端分析服务
    fetch('/api/analytics/track', {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify({
        event,
        properties: {
          ...properties,
          timestamp: Date.now(),
          session_id: sessionStorage.getItem('session_id'),
          space_id: getCurrentSpaceId(),
        }
      })
    });
  }
}

// 使用示例
AnalyticsManager.track('space_created', {
  domain_length: domain.length,
  is_premium: isPremium,
  duration_days: durationDays
});

AnalyticsManager.track('collaboration_started', {
  tool: 'whiteboard',
  user_count: users.length
});
```

## 🎯 成功指标与测试

### 性能目标
- **首屏加载**: < 2秒
- **WebSocket连接**: < 500ms
- **视频通话延迟**: < 200ms
- **并发支持**: 1000个同时空间
- **移动端帧率**: > 30fps

### 测试策略
```typescript
// tests/integration/space-creation.test.ts
describe('Space Creation Flow', () => {
  test('should create free space in under 5 seconds', async () => {
    const startTime = Date.now();
    
    const response = await request(app)
      .post('/api/spaces/create')
      .send({ duration_days: 7 })
      .expect(200);
    
    expect(Date.now() - startTime).toBeLessThan(5000);
    expect(response.body.domain).toMatch(/^[a-z0-9]{10,}\.keepbox\.space$/);
  });
  
  test('should handle concurrent space creation', async () => {
    const promises = Array.from({ length: 100 }, () =>
      request(app).post('/api/spaces/create').send({ duration_days: 1 })
    );
    
    const results = await Promise.all(promises);
    const domains = results.map(r => r.body.domain);
    
    // 确保所有域名唯一
    expect(new Set(domains).size).toBe(domains.length);
  });
});
```

---

通过这个渐进式的技术实现路径，Keep Box 将从现有的文件分享工具逐步演进为功能完整的即时协作空间平台，同时保持系统的稳定性和用户体验的连贯性。