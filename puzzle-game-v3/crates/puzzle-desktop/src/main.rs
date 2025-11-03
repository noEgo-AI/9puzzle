use puzzle_lib::{GameState, GameStats, init_game, move_tile, get_game_stats, check_win};
use serde_json::json;

#[tauri::command]
fn get_initial_board() -> GameState {
    init_game()
}

#[tauri::command]
fn shuffle_board() -> GameState {
    init_game()
}

#[tauri::command]
fn move_tile_command(mut state: GameState, tile_index: usize) -> GameState {
    move_tile(state, tile_index)
}

#[tauri::command]
fn get_stats(state: GameState) -> GameStats {
    get_game_stats(&state)
}

#[tauri::command]
fn reset_game() -> GameState {
    init_game()
}

fn main() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![
            get_initial_board,
            shuffle_board,
            move_tile_command,
            get_stats,
            reset_game
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
