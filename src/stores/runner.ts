import type { GameRunnerStatus } from '~/types/GameRunnerStatus'

/** Whether the game is starting or running, as reported by the backend's `game_status` event. */
export const useRunnerStore = defineStore('runnerStore', () => {
  const status = ref<GameRunnerStatus>('idle')
  /** What the game was launched with: a profile or save name. */
  const runningWith = ref('')

  async function init() {
    try {
      status.value = await useTauriInvoke<GameRunnerStatus>('get_game_status')
    }
    catch (error) {
      console.error('Failed to read the game status:', error)
    }
    return useTauriListener<GameRunnerStatus>('game_status', (event) => {
      status.value = event.payload
    })
  }

  async function start(gameId: string, profileId: string, label: string, saveName?: string) {
    status.value = 'starting'
    runningWith.value = label
    try {
      await useTauriInvoke('start_game', { gameId, profileId, saveName: saveName ?? null })
    }
    catch (error) {
      console.error('Failed to start the game:', error)
      status.value = 'idle'
      throw error
    }
  }

  async function stop() {
    try {
      await useTauriInvoke('stop_game')
    }
    catch (error) {
      console.error('Failed to stop the game:', error)
    }
    finally {
      status.value = 'idle'
    }
  }

  return {
    status,
    runningWith,
    init,
    start,
    stop,
  }
})
