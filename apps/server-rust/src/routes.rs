use axum::{routing::get, Json, Router};
use serde::Serialize;

#[derive(Serialize)]
pub struct HealthCheck {
    pub status: String,
    pub message: String,
}

pub async fn health_check() -> Json<HealthCheck> {
    Json(HealthCheck {
        status: "ok".to_string(),
        message: "Server is running".to_string(),
    })
}

pub fn create_routes() -> Router {
    Router::new()
        .route("/api/health", get(health_check))
    // [AI_ROUTE_INJECTION]
    // AI 注入点：在此处添加新路由
    // 示例：.route("/api/users", get(list_users).post(create_user))
}
