<script lang="ts">
  import { onMount } from "svelte";
  import { getInitialBoard, moveTile, shuffleBoard, resetGame, isTauriApp, type GameState } from "$lib/api";

  let gameState: GameState | null = $state(null);
  let loading = $state(true);
  let error = $state<string | null>(null);
  let moves = $state(0);
  let elapsedTime = $state(0);
  let timerInterval: number | null = null;

  // 게임 초기화
  async function initGame() {
    try {
      loading = true;
      error = null;
      gameState = await getInitialBoard();
      moves = gameState.moves;
      startTimer();
    } catch (e) {
      error = e instanceof Error ? e.message : "Failed to initialize game";
    } finally {
      loading = false;
    }
  }

  // 타일 클릭
  async function handleTileClick(index: number) {
    if (!gameState || gameState.is_won) return;

    try {
      gameState = await moveTile(gameState, index);
      moves = gameState.moves;

      if (gameState.is_won) {
        stopTimer();
      }
    } catch (e) {
      error = e instanceof Error ? e.message : "Failed to move tile";
    }
  }

  // 새 게임
  async function handleNewGame() {
    try {
      stopTimer();
      gameState = await shuffleBoard();
      moves = 0;
      elapsedTime = 0;
      startTimer();
    } catch (e) {
      error = e instanceof Error ? e.message : "Failed to start new game";
    }
  }

  // 리셋
  async function handleReset() {
    try {
      stopTimer();
      gameState = await resetGame();
      moves = 0;
      elapsedTime = 0;
      startTimer();
    } catch (e) {
      error = e instanceof Error ? e.message : "Failed to reset game";
    }
  }

  // 타이머 시작
  function startTimer() {
    stopTimer();
    timerInterval = window.setInterval(() => {
      elapsedTime++;
    }, 1000);
  }

  // 타이머 중지
  function stopTimer() {
    if (timerInterval !== null) {
      clearInterval(timerInterval);
      timerInterval = null;
    }
  }

  // 시간 포맷팅
  function formatTime(seconds: number): string {
    const mins = Math.floor(seconds / 60);
    const secs = seconds % 60;
    return `${mins.toString().padStart(2, "0")}:${secs.toString().padStart(2, "0")}`;
  }

  // 빈 칸 위치 찾기
  function getEmptyIndex(): number {
    return gameState?.tiles.indexOf(0) ?? -1;
  }

  // 타일이 클릭 가능한지 확인
  function canClickTile(index: number): boolean {
    if (!gameState) return false;
    const emptyIndex = getEmptyIndex();
    const row = Math.floor(index / 3);
    const col = index % 3;
    const emptyRow = Math.floor(emptyIndex / 3);
    const emptyCol = emptyIndex % 3;

    return (
      (row === emptyRow && Math.abs(col - emptyCol) === 1) ||
      (col === emptyCol && Math.abs(row - emptyRow) === 1)
    );
  }

  onMount(() => {
    initGame();
    return () => stopTimer();
  });
</script>

<main class="container">
  <div class="header">
    <h1>🧩 9-Puzzle Game</h1>
    <p class="subtitle">{isTauriApp() ? "📱 Desktop App" : "🌐 Web App"}</p>
  </div>

  {#if error}
    <div class="error">
      <p>❌ Error: {error}</p>
      <button onclick={initGame}>Try Again</button>
    </div>
  {/if}

  {#if loading}
    <p class="loading">Loading...</p>
  {:else if gameState}
    <div class="game-info">
      <div class="stat">
        <span class="label">Moves:</span>
        <span class="value">{moves}</span>
      </div>
      <div class="stat">
        <span class="label">Time:</span>
        <span class="value">{formatTime(elapsedTime)}</span>
      </div>
    </div>

    <div class="grid-container">
      {#each gameState.tiles as tile, index (index)}
        <button
          class="tile"
          class:empty={tile === 0}
          class:clickable={canClickTile(index) && !gameState.is_won}
          onclick={() => handleTileClick(index)}
          disabled={gameState.is_won}
        >
          {#if tile !== 0}
            <span>{tile}</span>
          {/if}
        </button>
      {/each}
    </div>

    {#if gameState.is_won}
      <div class="win-message">
        <h2>🎉 Puzzle Solved! 🎉</h2>
        <p>You solved it in {moves} moves and {formatTime(elapsedTime)}!</p>
      </div>
    {/if}

    <div class="controls">
      <button class="btn btn-primary" onclick={handleNewGame}>
        🔀 New Game
      </button>
      <button class="btn btn-secondary" onclick={handleReset}>
        🔄 Reset
      </button>
    </div>
  {/if}
</main>

<style>
  :root {
    font-family: -apple-system, BlinkMacSystemFont, "Segoe UI", Roboto, "Helvetica Neue", Arial, sans-serif;
    font-size: 16px;
    line-height: 1.5;
    font-weight: 400;

    color: #0f0f0f;
    background: linear-gradient(135deg, #667eea 0%, #764ba2 100%);
    min-height: 100vh;

    font-synthesis: none;
    text-rendering: optimizeLegibility;
    -webkit-font-smoothing: antialiased;
    -moz-osx-font-smoothing: grayscale;
    -webkit-text-size-adjust: 100%;
  }

  .container {
    margin: 0;
    padding: 2rem;
    display: flex;
    flex-direction: column;
    justify-content: center;
    align-items: center;
    min-height: 100vh;
  }

  .header {
    text-align: center;
    margin-bottom: 2rem;
    color: white;
  }

  .header h1 {
    font-size: 3rem;
    margin: 0;
    font-weight: 700;
  }

  .subtitle {
    font-size: 1.2rem;
    margin: 0.5rem 0 0;
    opacity: 0.9;
  }

  .game-info {
    display: flex;
    gap: 2rem;
    justify-content: center;
    margin-bottom: 2rem;
    background: rgba(255, 255, 255, 0.1);
    padding: 1rem 2rem;
    border-radius: 12px;
    backdrop-filter: blur(10px);
  }

  .stat {
    display: flex;
    align-items: center;
    gap: 0.5rem;
    color: white;
    font-size: 1.2rem;
  }

  .stat .label {
    font-weight: 600;
  }

  .stat .value {
    font-size: 1.5rem;
    font-weight: 700;
    min-width: 80px;
  }

  .grid-container {
    display: grid;
    grid-template-columns: repeat(3, 100px);
    grid-template-rows: repeat(3, 100px);
    gap: 8px;
    margin-bottom: 2rem;
    padding: 2rem;
    background: rgba(255, 255, 255, 0.95);
    border-radius: 16px;
    box-shadow: 0 20px 60px rgba(0, 0, 0, 0.3);
  }

  .tile {
    width: 100px;
    height: 100px;
    font-size: 2rem;
    font-weight: 700;
    border: none;
    border-radius: 8px;
    background: linear-gradient(135deg, #667eea 0%, #764ba2 100%);
    color: white;
    cursor: pointer;
    transition: all 0.2s ease;
    display: flex;
    align-items: center;
    justify-content: center;
    box-shadow: 0 4px 15px rgba(102, 126, 234, 0.4);
  }

  .tile:hover:not(:disabled):not(.empty) {
    transform: translateY(-4px);
    box-shadow: 0 8px 25px rgba(102, 126, 234, 0.6);
  }

  .tile:active:not(:disabled):not(.empty) {
    transform: translateY(-2px);
  }

  .tile.empty {
    background: rgba(255, 255, 255, 0.3);
    cursor: default;
    box-shadow: inset 0 2px 8px rgba(0, 0, 0, 0.1);
    color: transparent;
  }

  .tile:disabled {
    opacity: 0.8;
    cursor: default;
  }

  .controls {
    display: flex;
    gap: 1rem;
    justify-content: center;
  }

  .btn {
    padding: 0.8rem 1.5rem;
    font-size: 1rem;
    font-weight: 600;
    border: none;
    border-radius: 8px;
    cursor: pointer;
    transition: all 0.3s ease;
    text-transform: uppercase;
    letter-spacing: 0.5px;
  }

  .btn-primary {
    background: linear-gradient(135deg, #667eea 0%, #764ba2 100%);
    color: white;
    box-shadow: 0 4px 15px rgba(102, 126, 234, 0.4);
  }

  .btn-primary:hover {
    transform: translateY(-2px);
    box-shadow: 0 8px 25px rgba(102, 126, 234, 0.6);
  }

  .btn-secondary {
    background: rgba(255, 255, 255, 0.2);
    color: white;
    border: 2px solid white;
    backdrop-filter: blur(10px);
  }

  .btn-secondary:hover {
    background: rgba(255, 255, 255, 0.3);
  }

  .win-message {
    text-align: center;
    margin: 1rem 0;
    padding: 1.5rem;
    background: linear-gradient(135deg, #84fab0 0%, #8fd3f4 100%);
    border-radius: 12px;
    color: #0f0f0f;
    animation: slideIn 0.5s ease;
  }

  .win-message h2 {
    font-size: 2rem;
    margin: 0 0 0.5rem;
  }

  .win-message p {
    margin: 0;
    font-size: 1.1rem;
  }

  .error {
    padding: 1.5rem;
    background: rgba(255, 100, 100, 0.2);
    border: 2px solid #ff6464;
    border-radius: 8px;
    color: white;
    text-align: center;
    margin-bottom: 2rem;
  }

  .error button {
    margin-top: 1rem;
    padding: 0.5rem 1rem;
    background: white;
    color: #ff6464;
    border: none;
    border-radius: 4px;
    cursor: pointer;
    font-weight: 600;
  }

  .loading {
    color: white;
    font-size: 1.2rem;
  }

  @keyframes slideIn {
    from {
      opacity: 0;
      transform: translateY(-20px);
    }
    to {
      opacity: 1;
      transform: translateY(0);
    }
  }

  @media (prefers-color-scheme: dark) {
    :root {
      color: #f6f6f6;
    }
  }
</style>
