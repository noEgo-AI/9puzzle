use serde::{Deserialize, Serialize};
use rand::seq::SliceRandom;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GameState {
    pub tiles: Vec<u8>,
    pub moves: u32,
    pub is_won: bool,
    pub start_time: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GameStats {
    pub moves: u32,
    pub time: u32,
    pub is_won: bool,
}

pub fn init_game() -> GameState {
    GameState {
        tiles: shuffle_tiles(),
        moves: 0,
        is_won: false,
        start_time: std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_secs() as i64,
    }
}

fn shuffle_tiles() -> Vec<u8> {
    let mut tiles: Vec<u8> = (0..9).collect();
    let mut rng = rand::thread_rng();

    // Fisher-Yates shuffle
    loop {
        tiles.shuffle(&mut rng);

        // 9-puzzle은 모든 배열이 풀 수 있는 것은 아님
        // 짝수 inversions를 가진 상태만 풀 수 있음
        if get_inversion_count(&tiles) % 2 == 0 {
            break;
        }
    }

    tiles
}

fn get_inversion_count(tiles: &[u8]) -> u32 {
    let mut count = 0;
    for i in 0..tiles.len() {
        for j in (i + 1)..tiles.len() {
            if tiles[i] != 0 && tiles[j] != 0 && tiles[i] > tiles[j] {
                count += 1;
            }
        }
    }
    count
}

pub fn get_valid_moves(tiles: &[u8]) -> Vec<usize> {
    let empty_index = tiles.iter().position(|&x| x == 0).unwrap();
    let row = empty_index / 3;
    let col = empty_index % 3;

    let mut valid_moves = Vec::new();

    if row > 0 {
        valid_moves.push(empty_index - 3);
    }
    if row < 2 {
        valid_moves.push(empty_index + 3);
    }
    if col > 0 {
        valid_moves.push(empty_index - 1);
    }
    if col < 2 {
        valid_moves.push(empty_index + 1);
    }

    valid_moves
}

pub fn move_tile(mut state: GameState, tile_index: usize) -> GameState {
    let empty_index = state.tiles.iter().position(|&x| x == 0).unwrap();
    let valid_moves = get_valid_moves(&state.tiles);

    if !valid_moves.contains(&tile_index) {
        return state;
    }

    state.tiles.swap(empty_index, tile_index);
    state.moves += 1;
    state.is_won = check_win(&state.tiles);

    state
}

pub fn check_win(tiles: &[u8]) -> bool {
    for i in 0..8 {
        if tiles[i] != (i + 1) as u8 {
            return false;
        }
    }
    tiles[8] == 0
}

pub fn get_game_stats(state: &GameState) -> GameStats {
    let current_time = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_secs() as i64;
    let elapsed = (current_time - state.start_time) as u32;

    GameStats {
        moves: state.moves,
        time: elapsed,
        is_won: state.is_won,
    }
}
