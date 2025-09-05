use actix::{Actor, ActorContext, AsyncContext, Handler, Message, StreamHandler};
use actix_web::{web, Error, HttpRequest, HttpResponse};
use actix_web_actors::ws;
use serde::{Deserialize, Serialize};
use std::time::{Duration, Instant};
use uuid::Uuid;
use crate::spaces::{SpaceManager, SessionManager, WsMessage};
use std::sync::Arc;

/// WebSocket连接的心跳间隔
const HEARTBEAT_INTERVAL: Duration = Duration::from_secs(5);
/// 客户端心跳超时时间
const CLIENT_TIMEOUT: Duration = Duration::from_secs(10);

/// WebSocket连接actor
pub struct WebSocketConnection {
    /// 用户ID
    user_id: String,
    /// 空间域名
    space_domain: String,
    /// 最后心跳时间
    hb: Instant,
    /// 会话管理器引用
    session_manager: Arc<SessionManager>,
}

impl WebSocketConnection {
    pub fn new(space_domain: String, user_id: String, session_manager: Arc<SessionManager>) -> Self {
        Self {
            user_id,
            space_domain,
            hb: Instant::now(),
            session_manager,
        }
    }

    /// 启动心跳检查
    fn hb(&self, ctx: &mut <Self as Actor>::Context) {
        ctx.run_interval(HEARTBEAT_INTERVAL, |act, ctx| {
            // 检查客户端心跳超时
            if Instant::now().duration_since(act.hb) > CLIENT_TIMEOUT {
                warn!("WebSocket Client heartbeat failed, disconnecting!");
                ctx.stop();
                return;
            }

            ctx.ping(b"");
        });
    }
}

impl Actor for WebSocketConnection {
    type Context = ws::WebsocketContext<Self>;

    /// 当WebSocket连接建立时调用
    fn started(&mut self, ctx: &mut Self::Context) {
        // 启动心跳检查
        self.hb(ctx);

        info!("WebSocket connection started for user {} in space {}", 
              self.user_id, self.space_domain);
    }

    /// 当WebSocket连接停止时调用
    fn stopped(&mut self, _ctx: &mut Self::Context) {
        // 处理用户断开连接
        let session_manager = Arc::clone(&self.session_manager);
        let user_id = self.user_id.clone();
        
        actix::spawn(async move {
            if let Err(e) = session_manager.disconnect_user(&user_id).await {
                error!("Error disconnecting user {}: {}", user_id, e);
            }
        });
        
        info!("WebSocket connection stopped for user {} in space {}", 
              self.user_id, self.space_domain);
    }
}

/// WebSocket消息处理
impl StreamHandler<Result<ws::Message, ws::ProtocolError>> for WebSocketConnection {
    fn handle(&mut self, msg: Result<ws::Message, ws::ProtocolError>, ctx: &mut Self::Context) {
        match msg {
            Ok(ws::Message::Ping(msg)) => {
                self.hb = Instant::now();
                ctx.pong(&msg);
            }
            Ok(ws::Message::Pong(_)) => {
                self.hb = Instant::now();
            }
            Ok(ws::Message::Text(text)) => {
                let text = text.trim();
                if text.is_empty() {
                    return;
                }

                // 处理收到的JSON消息
                match serde_json::from_str::<ClientMessage>(text) {
                    Ok(client_msg) => {
                        self.handle_client_message(client_msg, ctx);
                    }
                    Err(e) => {
                        warn!("Failed to parse WebSocket message: {}", e);
                        ctx.text(serde_json::to_string(&WsMessage::Error {
                            message: "Invalid message format".to_string(),
                        }).unwrap_or_default());
                    }
                }
            }
            Ok(ws::Message::Binary(_)) => {
                warn!("Binary WebSocket messages not supported");
            }
            Ok(ws::Message::Close(reason)) => {
                info!("WebSocket closed: {:?}", reason);
                ctx.stop();
            }
            _ => ctx.stop(),
        }
    }
}

impl WebSocketConnection {
    /// 处理客户端消息
    fn handle_client_message(&mut self, msg: ClientMessage, ctx: &mut ws::WebsocketContext<Self>) {
        let session_manager = Arc::clone(&self.session_manager);
        let user_id = self.user_id.clone();
        let space_domain = self.space_domain.clone();

        match msg {
            ClientMessage::Ping => {
                // 处理心跳
                let fut = async move {
                    if let Err(e) = session_manager.handle_user_ping(&user_id).await {
                        error!("Error handling user ping: {}", e);
                    }
                };
                actix::spawn(fut);
                
                ctx.text(serde_json::to_string(&WsMessage::Pong).unwrap_or_default());
            }
            ClientMessage::ChatMessage { content } => {
                // 处理聊天消息
                let message = WsMessage::ChatMessage {
                    user_id: user_id.clone(),
                    nickname: "User".to_string(), // TODO: 从session获取
                    content,
                    timestamp: chrono::Utc::now(),
                };

                let fut = async move {
                    if let Err(e) = session_manager.broadcast_to_space(&space_domain, message).await {
                        error!("Error broadcasting chat message: {}", e);
                    }
                };
                actix::spawn(fut);
            }
            ClientMessage::WhiteboardStroke { stroke_data } => {
                // 处理白板笔画
                let message = WsMessage::WhiteboardStroke {
                    user_id: user_id.clone(),
                    stroke_data,
                };

                let fut = async move {
                    if let Err(e) = session_manager.broadcast_to_space(&space_domain, message).await {
                        error!("Error broadcasting whiteboard stroke: {}", e);
                    }
                };
                actix::spawn(fut);
            }
        }
    }
}

/// 客户端发送的消息类型
#[derive(Debug, Deserialize)]
#[serde(tag = "type")]
pub enum ClientMessage {
    #[serde(rename = "ping")]
    Ping,
    #[serde(rename = "chat_message")]
    ChatMessage { content: String },
    #[serde(rename = "whiteboard_stroke")]
    WhiteboardStroke { stroke_data: crate::spaces::StrokeData },
}

/// 实现WebSocket连接trait，用于SessionManager
pub struct ActixWebSocketConnection {
    addr: actix::Addr<WebSocketConnection>,
}

impl ActixWebSocketConnection {
    pub fn new(addr: actix::Addr<WebSocketConnection>) -> Self {
        Self { addr }
    }
}

impl crate::spaces::session::WebSocketConnection for ActixWebSocketConnection {
    fn send(&self, message: WsMessage) -> anyhow::Result<()> {
        if let Ok(json) = serde_json::to_string(&message) {
            self.addr.do_send(SendMessage(json));
        }
        Ok(())
    }

    fn close(&self) -> anyhow::Result<()> {
        self.addr.do_send(CloseConnection);
        Ok(())
    }
}

/// 发送消息到WebSocket连接
#[derive(Message)]
#[rtype(result = "()")]
struct SendMessage(String);

impl Handler<SendMessage> for WebSocketConnection {
    type Result = ();

    fn handle(&mut self, msg: SendMessage, ctx: &mut Self::Context) {
        ctx.text(msg.0);
    }
}

/// 关闭WebSocket连接
#[derive(Message)]
#[rtype(result = "()")]
struct CloseConnection;

impl Handler<CloseConnection> for WebSocketConnection {
    type Result = ();

    fn handle(&mut self, _msg: CloseConnection, ctx: &mut Self::Context) {
        ctx.stop();
    }
}

/// WebSocket连接处理函数
pub async fn websocket_handler(
    req: HttpRequest,
    stream: web::Payload,
    path: web::Path<String>,
    session_manager: web::Data<Arc<SessionManager>>,
) -> Result<HttpResponse, Error> {
    let space_domain = path.into_inner();
    let user_id = format!("user_{}", Uuid::new_v4().simple());
    
    info!("New WebSocket connection request for space: {}, user: {}", space_domain, user_id);
    
    let ws_connection = WebSocketConnection::new(
        space_domain.clone(),
        user_id.clone(),
        Arc::clone(&**session_manager),
    );
    
    let resp = ws::start(ws_connection, &req, stream)?;
    Ok(resp)
}