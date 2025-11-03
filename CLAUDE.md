Tauri + Svelte + Axum 9-Puzzle 앱 구축 가이드

(Rust 로직 공유 아키텍처)

이 문서는 Svelte를 프런트엔드로 사용하고, Rust의 핵심 로직을 공유하는 9-Puzzle 애플리케이션을 구축하는 방법을 안내합니다.

이 앱은 두 가지 타겟을 가집니다:

데스크톱 앱: Tauri를 백엔드로 사용합니다.

웹 앱: Axum을 백엔드(웹 서버)로 사용합니다.

참고하신 블로그의 퍼즐 로직을 Rust로 구현하여 두 백엔드가 공유하는 방식입니다.

1. 📁 프로젝트 구조 (Rust 워크스페이스)

코드 재사용을 위해 Rust의 워크스페이스(Workspace) 기능을 사용하는 것이 가장 이상적입니다.

/9-puzzle-project
├── Cargo.toml          # 👈 Rust 워크스페이스 설정 파일
|
├── ui/                 # 👈 Svelte 프런트엔드
│   ├── src/
│   │   ├── App.svelte  # 👈 메인 UI 컴포넌트
│   │   └── api.js      # 👈 Tauri/Axum 통신 분기 로직
│   └── package.json
│
├── core-logic/         # 👈 [핵심] 공통 퍼즐 로직 (Rust Crate)
│   ├── Cargo.toml
│   └── src/lib.rs
│
├── src-tauri/          # 👈 Tauri 데스크톱 백엔드
│   ├── Cargo.toml      # (core-logic 의존성 추가)
│   ├── tauri.conf.json
│   └── src/main.rs
│
└── axum-server/        # 👈 Axum 웹 백엔드
├── Cargo.toml      # (core-logic 의존성 추가)
└── src/main.rs


워크스페이스 설정 (/Cargo.toml)

[workspace]
members = [
"core-logic",
"src-tauri",
"axum-server"
]


2. 🧩 Step 1: core-logic 공통 로직 구현

가장 먼저, 퍼즐의 상태 관리, 섞기, 이동, 승리 판정 로직을 담은 core-logic 라이브러리를 만듭니다.

core-logic/src/lib.rs

use serde::{Deserialize, Serialize};
use rand::seq::SliceRandom;
use rand::thread_rng;

// 퍼즐 판의 상태 (UI와 주고받을 데이터)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BoardState {
// 0~8까지의 숫자 배열. 0은 빈 칸을 의미합니다.
tiles: Vec<u8>,
is_solved: bool,
}

// 새 게임(풀린 상태) 보드 생성
pub fn create_board() -> BoardState {
BoardState {
tiles: (1..9).collect::<Vec<u8>>(), // [1, 2, 3, 4, 5, 6, 7, 8]
is_solved: true,
}
}

// 보드 섞기 (참고: 블로그의 로직을 단순화)
// 중요: 실제로는 '풀 수 있는' 상태로 섞는 알고리즘이 필요합니다.
// 여기서는 간단히 섞는 예시만 보여줍니다.
pub fn shuffle_board(mut board: BoardState) -> BoardState {
let mut rng = thread_rng();
let mut tiles_with_empty = board.tiles.clone();
tiles_with_empty.push(0); // 빈 칸(0) 추가
tiles_with_empty.shuffle(&mut rng); // 섞기

    board.tiles = tiles_with_empty;
    board.is_solved = check_win(&board.tiles);
    board
}

// 타일 이동 로직
pub fn move_tile(mut board: BoardState, tile_value: u8) -> BoardState {
if board.is_solved {
return board; // 이미 풀렸으면 이동 불가
}

    let empty_pos = board.tiles.iter().position(|&t| t == 0).unwrap();
    let tile_pos = board.tiles.iter().position(|&t| t == tile_value).unwrap();

    let (ex, ey) = (empty_pos % 3, empty_pos / 3);
    let (tx, ty) = (tile_pos % 3, tile_pos / 3);

    // 맨해튼 거리가 1인 경우(인접한 경우)에만 이동
    if (ex as i32 - tx as i32).abs() + (ey as i32 - ty as i32).abs() == 1 {
        board.tiles.swap(empty_pos, tile_pos);
    }
    
    board.is_solved = check_win(&board.tiles);
    board
}

// 승리 판정
pub fn check_win(tiles: &[u8]) -> bool {
let solved_tiles: Vec<u8> = (1..9).collect();
// 마지막 칸이 0(빈칸)인지, 1~8까지 순서대로인지 확인
if tiles[0..8] == solved_tiles[..] && tiles[8] == 0 {
true
} else {
false
}
}


3. 🖼️ Step 2: Svelte 프런트엔드 구현

Svelte UI는 퍼즐 판을 그리고, api.js를 통해 백엔드와 통신합니다.

ui/src/App.svelte

<script>
  import { onMount } from 'svelte';
  // api.js 에서 백엔드 통신 함수들을 가져옵니다.
  import { getInitialBoard, moveTile, shuffleBoard } from './api.js';

  let boardState = {
    tiles: [],
    is_solved: false
  };

  onMount(async () => {
    boardState = await getInitialBoard();
  });

  async function handleTileClick(tileValue) {
    if (tileValue === 0) return; // 빈 칸은 클릭 무시
    boardState = await moveTile(boardState, tileValue);
  }

  async function handleShuffle() {
    boardState = await shuffleBoard(boardState);
  }
</script>

<main class="container">
  <h1>9-Puzzle (Tauri / Web)</h1>

  <div class="grid-container">
    {#each boardState.tiles as tile (tile)}
      <button 
        class="tile"
        class:empty={tile === 0}
        on:click={() => handleTileClick(tile)}
      >
        {tile === 0 ? '' : tile}
      </button>
    {/each}
  </div>

  <button class="shuffle-btn" on:click={handleShuffle}>
    Shuffle
  </button>

{#if boardState.is_solved}
<h2 class="solved-message">🎉 Solved! 🎉</h2>
{/if}
</main>

<style>
  /* ... (퍼즐판을 위한 CSS 스타일) ... */
  .grid-container {
    display: grid;
    grid-template-columns: repeat(3, 100px);
    grid-template-rows: repeat(3, 100px);
    gap: 5px;
  }
  .tile {
    width: 100px;
    height: 100px;
    font-size: 2em;
  }
  .empty { background-color: #ccc; }
  .shuffle-btn { margin-top: 20px; }
  .solved-message { color: green; }
</style>


ui/src/api.js (가장 중요한 분기 로직)

// Tauri API가 로드되었는지 확인
const isTauri = !!window.__TAURI__;
let invoke; // tauri invoke 함수

if (isTauri) {
// 동적으로 tauri api를 import 합니다.
// 웹 환경에서는 이 import가 실패하거나 실행되지 않습니다.
import('@tauri-apps/api/tauri').then(tauri => {
invoke = tauri.invoke;
});
}

// 웹 서버의 기본 URL (Axum 서버 주소)
const WEB_API_URL = '[http://127.0.0.1:3000/api](http://127.0.0.1:3000/api)';

/**
* 게임 보드를 초기화합니다.
  */
  export async function getInitialBoard() {
  if (isTauri) {
  return await invoke('get_initial_board');
  } else {
  const res = await fetch(`${WEB_API_URL}/new`);
  return await res.json();
  }
  }

/**
* 보드를 섞습니다.
  */
  export async function shuffleBoard(currentState) {
  if (isTauri) {
  return await invoke('shuffle_board', { board: currentState });
  } else {
  const res = await fetch(`${WEB_API_URL}/shuffle`, {
  method: 'POST',
  headers: { 'Content-Type': 'application/json' },
  body: JSON.stringify(currentState),
  });
  return await res.json();
  }
  }

/**
* 타일을 이동시킵니다.
  */
  export async function moveTile(currentState, tileValue) {
  if (isTauri) {
  return await invoke('move_tile', { board: currentState, tileValue });
  } else {
  const res = await fetch(`${WEB_API_URL}/move`, {
  method: 'POST',
  headers: { 'Content-Type': 'application/json' },
  body: JSON.stringify({ board: currentState, tileValue }),
  });
  return await res.json();
  }
  }



4. 🖥️ Step 3: src-tauri 데스크톱 백엔드

src-tauri는 core-logic를 의존성으로 추가하고, Svelte에서 호출할 invoke 커맨드들을 정의합니다.

src-tauri/Cargo.toml (일부)

[dependencies]
tauri = { version = "1.5", features = ["shell-open"] }
serde = { version = "1.0", features = ["derive"] }
serde_json = "1.0"

# 워크스페이스의 core-logic crate 참조
core-logic = { path = "../core-logic" }


src-tauri/src/main.rs

// core-logic에서 구현한 함수들을 가져옵니다.
use core_logic::{BoardState, create_board, shuffle_board, move_tile};

// Tauri 커맨드 정의
#[tauri::command]
fn get_initial_board() -> BoardState {
create_board() // core-logic 함수 호출
}

#[tauri::command]
fn shuffle_board(board: BoardState) -> BoardState {
shuffle_board(board) // core-logic 함수 호출
}

#[tauri::command]
fn move_tile(board: BoardState, tile_value: u8) -> BoardState {
move_tile(board, tile_value) // core-logic 함수 호출
}

fn main() {
tauri::Builder::default()
// 정의한 커맨드들을 핸들러에 등록
.invoke_handler(tauri::generate_handler![
get_initial_board,
shuffle_board,
move_tile
])
.run(tauri::generate_context!())
.expect("error while running tauri application");
}


5. 🌐 Step 4: axum-server 웹 백엔드

axum-server도 똑같이 core-logic를 의존성으로 추가하고, Svelte에서 fetch로 호출할 API 엔드포인트를 정의합니다.

axum-server/Cargo.toml (일부)

[dependencies]
axum = "0.7"
tokio = { version = "1.0", features = ["full"] }
serde = { version = "1.0", features = ["derive"] }
serde_json = "1.0"
tower-http = { version = "0.5", features = ["cors"] }

# 워크스페이스의 core-logic crate 참조
core-logic = { path = "../core-logic" }


axum-server/src/main.rs

use axum::{
routing::{get, post},
Json, Router,
};
use core_logic::{BoardState, create_board, move_tile, shuffle_board}; // core-logic 함수들
use serde::Deserialize;
use tower_http::cors::CorsLayer;

// '/api/move' 요청 시 받을 JSON 본문
#[derive(Deserialize)]
struct MoveRequest {
board: BoardState,
tile_value: u8,
}

// API 핸들러들
async fn new_game_handler() -> Json<BoardState> {
Json(create_board()) // core-logic 함수 호출
}

async fn shuffle_handler(Json(board): Json<BoardState>) -> Json<BoardState> {
Json(shuffle_board(board)) // core-logic 함수 호출
}

async fn move_handler(Json(payload): Json<MoveRequest>) -> Json<BoardState> {
Json(move_tile(payload.board, payload.tile_value)) // core-logic 함수 호출
}

#[tokio::main]
async fn main() {
// Svelte UI (localhost:5173 등)에서의 fetch 요청을 허용 (CORS)
let cors = CorsLayer::new().allow_origin(tower_http::cors::Any);

    let app = Router::new()
        .route("/api/new", get(new_game_handler))
        .route("/api/shuffle", post(shuffle_handler))
        .route("/api/move", post(move_handler))
        .layer(cors);

    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000")
        .await
        .unwrap();
    println!("Axum 서버 실행 중: [http://127.0.0.1:3000](http://127.0.0.1:3000)");
    axum::serve(listener, app).await.unwrap();
}


6. 🚀 Step 5: 실행 및 빌드

데스크톱 앱 실행 (Tauri)

Svelte UI와 Tauri 백엔드를 동시에 실행합니다.

# /ui/ 폴더에서 실행
npm run tauri dev


웹 앱 실행 (Axum)

두 개의 터미널이 필요합니다.

# 터미널 1: Axum 웹 서버 실행
# /axum-server/ 폴더에서 실행
cargo run


# 터미널 2: Svelte 프런트엔드 개발 서버 실행
# /ui/ 폴더에서 실행
npm run dev
# (Svelte가 http://localhost:5173 등에서 실행됩니다)


이제 웹 브라우저에서 http://localhost:5173에 접속하면, Svelte UI가 http://127.0.0.1:3000의 Axum 서버와 통신하며 작동합니다.