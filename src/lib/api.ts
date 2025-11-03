// Tauri API가 로드되었는지 확인
let isTauri: boolean = false;
let invoke: any = null;

// 동적으로 tauri api 확인
try {
    if (typeof window !== 'undefined' && (window as any).__TAURI_CORE__) {
        isTauri = true;
        import('@tauri-apps/api/core').then(tauri => {
            invoke = tauri.invoke;
        }).catch(() => {
            isTauri = false;
        });
    }
} catch (e) {
    isTauri = false;
}

// 웹 서버의 기본 URL (Axum 서버 주소)
const WEB_API_URL = 'http://127.0.0.1:3000/api';

export interface GameState {
    tiles: number[];
    moves: number;
    is_won: boolean;
    start_time: number;
}

export interface GameStats {
    moves: number;
    time: number;
    is_won: boolean;
}

/**
 * 게임 보드를 초기화합니다.
 */
export async function getInitialBoard(): Promise<GameState> {
    if (isTauri && invoke) {
        return await invoke('get_initial_board');
    } else {
        const res = await fetch(`${WEB_API_URL}/new`);
        if (!res.ok) throw new Error('Failed to fetch initial board');
        return await res.json();
    }
}

/**
 * 보드를 섞습니다 (새 게임).
 */
export async function shuffleBoard(): Promise<GameState> {
    if (isTauri && invoke) {
        return await invoke('shuffle_board');
    } else {
        const res = await fetch(`${WEB_API_URL}/shuffle`);
        if (!res.ok) throw new Error('Failed to shuffle board');
        return await res.json();
    }
}

/**
 * 타일을 이동시킵니다.
 */
export async function moveTile(state: GameState, tileIndex: number): Promise<GameState> {
    if (isTauri && invoke) {
        return await invoke('move_tile_command', { state, tileIndex });
    } else {
        const res = await fetch(`${WEB_API_URL}/move`, {
            method: 'POST',
            headers: { 'Content-Type': 'application/json' },
            body: JSON.stringify({ state, tile_index: tileIndex }),
        });
        if (!res.ok) throw new Error('Failed to move tile');
        return await res.json();
    }
}

/**
 * 게임 통계를 가져옵니다.
 */
export async function getStats(state: GameState): Promise<GameStats> {
    if (isTauri && invoke) {
        return await invoke('get_stats', { state });
    } else {
        const res = await fetch(`${WEB_API_URL}/stats`, {
            method: 'POST',
            headers: { 'Content-Type': 'application/json' },
            body: JSON.stringify(state),
        });
        if (!res.ok) throw new Error('Failed to get stats');
        return await res.json();
    }
}

/**
 * 게임을 리셋합니다.
 */
export async function resetGame(): Promise<GameState> {
    if (isTauri && invoke) {
        return await invoke('reset_game');
    } else {
        const res = await fetch(`${WEB_API_URL}/reset`, {
            method: 'POST',
        });
        if (!res.ok) throw new Error('Failed to reset game');
        return await res.json();
    }
}

/**
 * 현재 환경이 Tauri인지 확인합니다.
 */
export function isTauriApp(): boolean {
    return isTauri;
}
