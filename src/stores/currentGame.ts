import type { Game, Group, ProfileSummary } from '~/types/games'
import type { Pack } from '~/types/packs'
import type { Profile } from '~/types/profiles'
import type { Save } from '~/types/saves'

/** The game and profile the user is working on, across every route, with their backend data. */
export const useCurrentGameStore = defineStore('currentGameStore', () => {
  const { data: settings } = useSettings()

  const chosenGameId = ref<Nullable<string>>(null)
  /** The chosen game, the default one until the user picks another. `app.vue` loads the settings first. */
  const gameId = computed(() => chosenGameId.value ?? settings.value!.defaultGame)
  const profileId = ref<Nullable<string>>(null)

  const opening = useOpenGame(gameId)
  const gameQuery = useGame(gameId)
  const packsQuery = usePacks(gameId)
  const savesQuery = useSaves(gameId)
  const profileQuery = useProfile(gameId, profileId)

  const game = computed<Nullable<Game>>(() => gameQuery.data.value)

  /** Loading state of the game itself (opening included). */
  const fetchStatus = computed<'pending' | 'success' | 'error'>(() => {
    if (opening.isError.value || gameQuery.isError.value)
      return 'error'
    return gameQuery.isSuccess.value
      ? 'success'
      : 'pending'
  })

  const profiles = computed<ProfileSummary[]>(() => game.value?.profiles ?? [])
  const groups = computed<Group[]>(() => game.value?.groups ?? [])
  const packs = computed<Pack[]>(() => packsQuery.data.value ?? [])
  const saves = computed<Save[]>(() => savesQuery.data.value ?? [])
  /** The selected profile, once loaded. */
  const profile = computed<Nullable<Profile>>(() => profileQuery.data.value?.id === profileId.value
    ? profileQuery.data.value
    : null)

  function setGameId(id: string) {
    chosenGameId.value = id
  }

  function setProfile(id: Nullable<string>) {
    profileId.value = id
  }

  /** Opens the game again after a failure. */
  async function retry() {
    if (opening.isError.value)
      await opening.refetch()
    else
      await gameQuery.refetch()
  }

  // Keep the selection on a profile of the selected game, the default one otherwise
  watch(game, (value) => {
    if (!value)
      return
    if (!value.profiles.some(p => p.id === profileId.value))
      profileId.value = value.defaultProfile ?? null
  }, { immediate: true })

  return {
    gameId,
    profileId,
    game,
    fetchStatus,
    profiles,
    groups,
    packs,
    saves,
    profile,
    setGameId,
    setProfile,
    retry,
  }
})
