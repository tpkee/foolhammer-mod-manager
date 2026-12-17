/** Profile actions shared by the profile switcher and the Profiles page. */
export function useProfileActions() {
  const { t } = useI18n()
  const currentGame = useCurrentGameStore()
  const draft = useDraftStore()
  const { toast } = useToastStore()
  const { mutateAsync: createProfileMutation } = useCreateProfile()
  const { mutateAsync: setDefaultProfile } = useSetDefaultProfile()

  /** Set while asking whether to save before switching; bind to `<dialog-switch-profile v-model:target>`. */
  const pendingSwitch = ref<Nullable<string>>(null)

  /** Makes a profile active, asking first if there are unsaved edits. */
  function switchTo(profileId: string) {
    if (profileId === currentGame.profileId)
      return
    if (draft.isDirty) {
      pendingSwitch.value = profileId
      return
    }
    currentGame.setProfile(profileId)
  }

  async function createProfile(options: { name: string, copyFrom?: Nullable<string>, makeDefault?: boolean }) {
    const created = await createProfileMutation({ gameId: currentGame.gameId, ...options })

    currentGame.setProfile(created.id)
    toast(t('profiles.toasts.created', { name: options.name }))
  }

  /** Makes a profile active, then runs `then`. With unsaved edits it asks first and `then` is skipped. */
  function activate(profileId: string, then?: () => void) {
    if (profileId !== currentGame.profileId && draft.isDirty) {
      switchTo(profileId)
      return
    }
    currentGame.setProfile(profileId)
    then?.()
  }

  async function duplicate(profileId = currentGame.profileId) {
    const current = currentGame.profiles.find(p => p.id === profileId)
    if (!current)
      return
    // The active profile is copied with its unsaved edits
    if (current.id === currentGame.profileId && draft.isDirty)
      await draft.save()

    const names = new Set(currentGame.profiles.map(p => p.name))
    let name = t('profiles.copyName', { name: current.name })
    for (let i = 2; names.has(name); i++)
      name = t('profiles.copyNameNumbered', { name: current.name, n: i })

    await createProfile({ name, copyFrom: current.id })
  }

  async function setDefault(profileId = currentGame.profileId) {
    const profile = currentGame.profiles.find(p => p.id === profileId)
    if (!profile)
      return
    await setDefaultProfile({ gameId: currentGame.gameId, profileId: profile.id })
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
