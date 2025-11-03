use axum::{
    extract::Json,
    routing::{get, post},
    Router,
};
use puzzle_lib::{GameState, GameStats, init_game, move_tile, get_game_stats};
use serde::{Deserialize, Serialize};
use tower_http::cors::CorsLayer;

#[derive(Debug, Serialize, Deserialize)]
struct MoveRequest {
    state: GameState,
    tile_index: usize,
}

#[derive(Debug, Serialize, Deserialize)]
struct GameResponse {
    state: GameState,
}

// 게임 초기화
async fn new_game() -> Json<GameState> {
    Json(init_game())
}

// 게임 섞기 (새 게임)
async fn shuffle() -> Json<GameState> {
    Json(init_game())
}

// 타일 이동
async fn move_tile_handler(Json(payload): Json<MoveRequest>) -> Json<GameState> {
    Json(move_tile(payload.state, payload.tile_index))
}

// 게임 통계
async fn get_stats(Json(state): Json<GameState>) -> Json<GameStats> {
    Json(get_game_stats(&state))
}

// 리셋
async fn reset() -> Json<GameState> {
    Json(init_game())
}

// 헬스 체크
async fn health() -> &'static str {
    "OK"
}

#[tokio::main]
async fn main() {
    // CORS 설정 (Svelte 프런트엔드에서 fetch 요청 허용)
    let cors = CorsLayer::permissive();

    let app = Router::new()
        .route("/api/health", get(health))
        .route("/api/new", get(new_game))
        .route("/api/shuffle", get(shuffle))
        .route("/api/move", post(move_tile_handler))
        .route("/api/stats", post(get_stats))
        .route("/api/reset", post(reset))
        .layer(cors);

    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000")
        .await
        .expect("Failed to bind to 127.0.0.1:3000");

    println!("🚀 Axum 서버 실행 중: http://127.0.0.1:3000");
    println!("📡 API: http://127.0.0.1:3000/api/*");

    axum::serve(listener, app)
        .await
        .expect("Server error");
}
