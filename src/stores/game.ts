import type { GameResponseDto, GroupResponseDto, ModResponseDto, PackResponseDto, ProfileResponseDto, ProfileSummaryDto, SaveResponseDto } from '~/types/dto'
import { z } from 'zod'
import { GameResponseSchema, PackResponseSchema, ProfileResponseSchema, SaveResponseSchema } from '~/schemas'

export const useGameStore = defineStore('gameStore', () => {
  const selectedGame = ref<Nullable<string>>(null)
  const selectedProfile = ref<Nullable<string>>(null)
  const currentGame = ref<Nullable<GameResponseDto>>(null)
  const packs = ref<PackResponseDto[]>([])
  const saves = ref<SaveResponseDto[]>([])
  const profile = ref<Nullable<ProfileResponseDto>>(null)

  const fetchStatus = ref<'pending' | 'success' | 'error'>('pending')

  // Getters
  const getProfiles = computed<ProfileSummaryDto[]>(() =>
    currentGame.value?.profiles ?? [],
  )

  const getProfile = computed<Nullable<ProfileResponseDto>>(() =>
    profile.value?.id === selectedProfile.value
      ? profile.value
      : null,
  )

  const getProfileMods = computed<ModResponseDto[]>(() =>
    getProfile.value?.mods ?? [],
  )

  const getGameMods = computed<PackResponseDto[]>(() => packs.value)

  const getSaves = computed<SaveResponseDto[]>(() => saves.value)

  const getGroups = computed<GroupResponseDto[]>(() =>
    currentGame.value?.groups ?? [],
  )

  // Actions
  function setProfile(profileId: Nullable<string>) {
    selectedProfile.value = profileId
  }

  function setGame(game: Nullable<GameResponseDto>) {
    currentGame.value = game

    if (!game) {
      packs.value = []
      saves.value = []
      selectedProfile.value = null
      return
    }

    // Keep the selection on a profile of this game
    if (!game.profiles.some(p => p.id === selectedProfile.value))
      setProfile(game.defaultProfile ?? null)
  }

  /** Reads the selected profile with its resolved mods. */
  async function fetchProfile() {
    const profileId = selectedProfile.value
    if (!profileId) {
      profile.value = null
      return
    }
    const loaded = ProfileResponseSchema.parse(await useTauriInvoke('get_profile', { profileId }))
    if (profileId === selectedProfile.value)
      profile.value = loaded
  }

  /**
   * Re-reads the selected game: its profile and group lists, installed packs, saves and the
   * selected profile. With `open`, the backend first stores the game and scans its folders.
   */
  async function fetchGame(options: { open?: boolean } = {}) {
    const gameId = selectedGame.value
    if (!gameId) {
      setGame(null)
      return
    }

    fetchStatus.value = 'pending'

    try {
      const raw = await useTauriInvoke(options.open
        ? 'open_game'
        : 'get_game', { gameId })
      const [rawPacks, rawSaves] = await Promise.all([
        useTauriInvoke('get_packs', { gameId }),
        useTauriInvoke('get_saves', { gameId }),
      ])
      if (gameId !== selectedGame.value)
        return
      const game = GameResponseSchema.parse(raw)
      setGame(game)
      packs.value = z.array(PackResponseSchema).parse(rawPacks)
      saves.value = z.array(SaveResponseSchema).parse(rawSaves)
      await fetchProfile()
      fetchStatus.value = 'success'
      return game
    }
    catch (error) {
      console.error('Failed to fetch game data:', error)
      fetchStatus.value = 'error'
      setGame(null)
      throw error
    }
  }

  function setGameId(gameId: Nullable<string>) {
    selectedGame.value = gameId
  }

  watch(selectedGame, (gameId) => {
    if (gameId) {
      fetchGame({ open: true }).catch(() => {})
    }
    else {
      setGame(null)
    }
  })

  watch(selectedProfile, () => {
    fetchProfile().catch(error => console.error('Failed to fetch the profile:', error))
  })

  return {
    selectedGame,
    selectedProfile,
    currentGame,
    fetchStatus,
    getProfiles,
    getProfile,
    getProfileMods,
    getGameMods,
    getSaves,
    getGroups,
    setGameId,
    setProfile,
    setGame,
    fetchGame,
  }
})
