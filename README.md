# 9-Puzzle Game - Tauri + Svelte + Axum

Tauri 데스크톱 앱과 Axum 웹 서버를 지원하는 9-Puzzle 게임입니다. Rust 워크스페이스를 사용하여 핵심 로직을 공유합니다.

## 프로젝트 구조

```
/
├── ui/                           # Svelte 프런트엔드 (SvelteKit)
├── puzzle-game-v3/               # Rust 워크스페이스
│   ├── crates/
│   │   ├── puzzle-lib/          # 공유 퍼즐 로직 (핵심)
│   │   ├── puzzle-desktop/      # Tauri 데스크톱 백엔드
│   │   └── puzzle-server/       # Axum 웹 서버 백엔드
│   └── Cargo.toml               # 워크스페이스 설정
```

## 기능

- ✨ **공유 로직**: Rust로 구현된 퍼즐 로직을 Tauri와 Axum에서 재사용
- 🖥️ **데스크톱 앱**: Tauri를 사용한 크로스 플랫폼 데스크톱 애플리케이션
- 🌐 **웹 앱**: Axum 웹 서버로 실행되는 웹 애플리케이션
- 🎮 **완전한 게임**: 타일 이동, 승리 판정, 이동 횟수/시간 추적
- 🎨 **아름다운 UI**: Svelte로 구현된 현대적 UI

## 시작하기

### 필수 환경
- Rust 1.70+
- Node.js 16+
- npm 또는 pnpm

### 웹 앱 실행 (Axum)

**터미널 1**: Axum 웹 서버 시작
```bash
cd puzzle-game-v3
cargo run -p puzzle-server
```

**터미널 2**: Svelte 프런트엔드 개발 서버
```bash
npm run dev
```

브라우저에서 http://localhost:5173 에 접속합니다.

### 데스크톱 앱 실행 (Tauri)

```bash
npm run tauri dev
```

## API 엔드포인트 (Axum 서버)

- `GET /api/health` - 헬스 체크
- `GET /api/new` - 새 게임 초기화
- `GET /api/shuffle` - 게임 섞기
- `POST /api/move` - 타일 이동
- `POST /api/stats` - 게임 통계
- `POST /api/reset` - 게임 리셋

## Tauri 커맨드

- `get_initial_board` - 새 게임 초기화
- `shuffle_board` - 게임 섞기
- `move_tile_command` - 타일 이동
- `get_stats` - 게임 통계
- `reset_game` - 게임 리셋

## 권장 IDE 설정

[VS Code](https://code.visualstudio.com/) +
[Svelte](https://marketplace.visualstudio.com/items?itemName=svelte.svelte-vscode) +
[Tauri](https://marketplace.visualstudio.com/items?itemName=tauri-apps.tauri-vscode) +
[rust-analyzer](https://marketplace.visualstudio.com/items?itemName=rust-lang.rust-analyzer)
