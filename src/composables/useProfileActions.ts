import type { ProfileResponseDto } from '~/types/dto'

/** Profile actions shared by the profile switcher and the Profiles page. */
export function useProfileActions() {
  const { t } = useI18n()
  const gameStore = useGameStore()
  const draft = useDraftStore()
  const { toast } = useToast()

  /** Set while asking whether to save before switching; bind to `<dialog-switch-profile v-model:target>`. */
  const pendingSwitch = ref<Nullable<string>>(null)

  /** Makes a profile active, asking first if there are unsaved edits. */
  function switchTo(profileId: string) {
    if (profileId === gameStore.selectedProfile)
      return
    if (draft.isDirty) {
      pendingSwitch.value = profileId
      return
    }
    gameStore.setProfile(profileId)
  }

  async function createProfile(options: { name: string, copyFrom?: Nullable<string>, makeDefault?: boolean }) {
    const gameId = gameStore.selectedGame
    if (!gameId)
      return

    const source = gameStore.getProfiles.find(p => p.id === options.copyFrom)
    const created = await useTauriInvoke<ProfileResponseDto>('create_profile', {
      payload: {
        gameId,
        name: options.name,
        default: !!options.makeDefault,
        manualMode: source?.manualMode ?? false,
        groups: source?.groups ?? [],
        mods: (source?.mods ?? [])
          .toSorted((a, b) => (a.order ?? 0) - (b.order ?? 0))
          .map((mod, i) => ({
            name: mod.name,
            enabled: mod.enabled,
            groups: mod.groups ?? null,
            order: i + 1,
          })),
      },
    })

    if (options.makeDefault)
      await useTauriInvoke('set_default_profile', { gameId, profileId: created.id })

    gameStore.setProfile(created.id)
    await gameStore.fetchGame()
    toast(t('profiles.toasts.created', { name: options.name }))
  }

  /** Makes a profile active, then runs `then`. With unsaved edits it asks first and `then` is skipped. */
  function activate(profileId: string, then?: () => void) {
    if (profileId !== gameStore.selectedProfile && draft.isDirty) {
      switchTo(profileId)
      return
    }
    gameStore.setProfile(profileId)
    then?.()
  }

  async function duplicate(profileId = gameStore.selectedProfile) {
    const current = gameStore.getProfiles.find(p => p.id === profileId)
    if (!current)
      return
    // The active profile is copied with its unsaved edits
    if (current.id === gameStore.selectedProfile && draft.isDirty)
      await draft.save()

    const names = new Set(gameStore.getProfiles.map(p => p.name))
    let name = t('profiles.copyName', { name: current.name })
    for (let i = 2; names.has(name); i++)
      name = t('profiles.copyNameNumbered', { name: current.name, n: i })

    await createProfile({ name, copyFrom: current.id })
  }

  async function setDefault(profileId = gameStore.selectedProfile) {
    const gameId = gameStore.selectedGame
    const profile = gameStore.getProfiles.find(p => p.id === profileId)
    if (!gameId || !profile)
      return
    await useTauriInvoke('set_default_profile', { gameId, profileId: profile.id })
    await gameStore.fetchGame()
    toast(t('profiles.toasts.isDefault', { name: profile.name }))
  }

  return {
    pendingSwitch,
    switchTo,
    activate,
    createProfile,
    duplicate,
    setDefault,
  }
}
