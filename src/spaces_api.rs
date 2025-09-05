use crate::spaces::{SpaceManager, CreateSpaceRequest, JoinSpaceRequest, SessionManager};
use crate::websocket;
use actix_web::{web, HttpRequest, HttpResponse, Result as ActixResult};
use serde_json::json;
use std::sync::Arc;

/// 创建空间
pub async fn create_space(
    space_manager: web::Data<Arc<SpaceManager>>,
    request: web::Json<CreateSpaceRequest>,
    _req: HttpRequest,
) -> ActixResult<HttpResponse> {
    match space_manager.create_space(request.into_inner()).await {
        Ok(response) => Ok(HttpResponse::Ok().json(response)),
        Err(e) => Ok(HttpResponse::BadRequest().json(json!({
            "error": e.to_string()
        })))
    }
}

/// 加入空间
pub async fn join_space(
    space_manager: web::Data<Arc<SpaceManager>>,
    path: web::Path<String>,
    request: web::Json<JoinSpaceRequest>,
    req: HttpRequest,
) -> ActixResult<HttpResponse> {
    let domain = path.into_inner();
    let mut join_request = request.into_inner();
    
    // 从请求中提取IP和User-Agent
    let connection_info = req.connection_info();
    let ip_address = connection_info.peer_addr().unwrap_or("unknown").to_string();
    let user_agent = req
        .headers()
        .get("user-agent")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("unknown")
        .to_string();
    
    match space_manager.join_space(&domain, join_request).await {
        Ok(mut response) => {
            // 注意：实际的IP和User-Agent设置需要在SessionManager中处理
            Ok(HttpResponse::Ok().json(response))
        }
        Err(e) => Ok(HttpResponse::BadRequest().json(json!({
            "error": e.to_string()
        })))
    }
}

/// 获取空间信息
pub async fn get_space_info(
    space_manager: web::Data<Arc<SpaceManager>>,
    path: web::Path<String>,
    _req: HttpRequest,
) -> ActixResult<HttpResponse> {
    let domain = path.into_inner();
    
    match space_manager.get_space_info(&domain).await {
        Ok(response) => Ok(HttpResponse::Ok().json(response)),
        Err(e) => {
            if e.to_string().contains("not found") {
                Ok(HttpResponse::NotFound().json(json!({
                    "error": "Space not found"
                })))
            } else {
                Ok(HttpResponse::InternalServerError().json(json!({
                    "error": e.to_string()
                })))
            }
        }
    }
}

/// 离开空间
pub async fn leave_space(
    space_manager: web::Data<Arc<SpaceManager>>,
    path: web::Path<(String, String)>,
    _req: HttpRequest,
) -> ActixResult<HttpResponse> {
    let (domain, user_id) = path.into_inner();
    
    match space_manager.leave_space(&domain, &user_id).await {
        Ok(_) => Ok(HttpResponse::Ok().json(json!({
            "message": "Left space successfully"
        }))),
        Err(e) => Ok(HttpResponse::BadRequest().json(json!({
            "error": e.to_string()
        })))
    }
}

/// 健康检查
pub async fn health_check() -> ActixResult<HttpResponse> {
    Ok(HttpResponse::Ok().json(json!({
        "status": "ok",
        "service": "keep-box-spaces"
    })))
}

/// 配置空间API路由
pub fn configure_routes(cfg: &mut web::ServiceConfig) {
    cfg.service(
        web::scope("/api/spaces")
            .route("/create", web::post().to(create_space))
            .route("/{domain}/join", web::post().to(join_space))
            .route("/{domain}/info", web::get().to(get_space_info))
            .route("/{domain}/leave/{user_id}", web::post().to(leave_space))
            .route("/health", web::get().to(health_check))
    ).service(
        web::scope("/ws")
            .route("/{domain}", web::get().to(websocket::websocket_handler))
    );
}