import type { GameStatus } from '~/types/runner'

/** The game run: status from the backend, plus what it was launched with. */
export const useRunnerStore = defineStore('runnerStore', () => {
  const { data } = useGameStatus()
  const { mutateAsync: startGame, isPending: isStarting } = useStartGame()
  const { mutateAsync: stopGame } = useStopGame()

  /** What the game was launched with: a profile or save name. */
  const runningWith = ref('')

  const status = computed<GameStatus>(() => isStarting.value && data.value === 'idle'
    ? 'starting'
    : data.value ?? 'idle')

  async function start(gameId: string, profileId: string, label: string, saveName?: string) {
    runningWith.value = label
    await startGame({ gameId, profileId, saveName })
  }

  async function stop() {
    try {
      await stopGame()
    }
    catch (error) {
      console.error('Failed to stop the game:', error)
    }
  }

  return { status, runningWith, start, stop }
})
