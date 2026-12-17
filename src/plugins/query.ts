import type { QueryKey } from '@tanstack/vue-query'
import type { UnlistenFn } from '@tauri-apps/api/event'
import { MutationCache, QueryClient, VueQueryPlugin } from '@tanstack/vue-query'
import { backendEvents as events } from '~/api/events'
import { gameKeys } from '~/api/games'
import { packKeys } from '~/api/packs'
import { profileKeys } from '~/api/profiles'
import { runnerKeys } from '~/api/runner'
import { saveKeys } from '~/api/saves'
import { settingsKeys } from '~/api/settings'

declare module '@tanstack/vue-query' {
  interface Register {
    mutationMeta: {
      invalidates?: QueryKey[] | ((variables: any, data: any) => QueryKey[])
    }
  }
}

function invalidate(keys: QueryKey[], client: QueryClient): Promise<unknown> {
  return Promise.all(keys.map(queryKey => client.invalidateQueries({ queryKey })))
}

export default defineNuxtPlugin({
  name: 'query',
  setup(nuxtApp) {
    const queryClient: QueryClient = new QueryClient({
      defaultOptions: {
        queries: {
          staleTime: Infinity,
          refetchOnWindowFocus: false,
          retry: false,
        },
      },
      mutationCache: new MutationCache({
        onSuccess: (data, variables, _, mutation) => {
          const keys = mutation.meta?.invalidates ?? []
          return invalidate(typeof keys === 'function'
            ? keys(variables, data)
            : keys, queryClient)
        },
      }),
    })
    nuxtApp.vueApp.use(VueQueryPlugin, { queryClient })

    // Some backend changes come from no mutation (the file watcher sees a pack added or removed, the game process starts or stops, etc.)
    const listeners: Promise<UnlistenFn>[] = [
      events.updateUserSettings.listen(() => invalidate([
        settingsKeys.all(),
      ], queryClient)),

      events.gameChanged.listen(({ payload }) => {
        const { gameId } = payload
        invalidate([
          ...(payload.packs
            ? [
                packKeys.list(gameId),
                gameKeys.detail(gameId),
                profileKeys.list(gameId),
              ]
            : []),
          ...(payload.saves
            ? [
                saveKeys.list(gameId),
              ]
            : []),
        ], queryClient)
      }),

      events.gameStatus.listen(({ payload }) => queryClient.setQueryData(runnerKeys.status(), payload)),
    ]

    // Avoid duplicate listeners on hot reload
    import.meta.hot?.dispose(() => listeners.forEach(p => p.then(unlisten => unlisten())))
  },
})
