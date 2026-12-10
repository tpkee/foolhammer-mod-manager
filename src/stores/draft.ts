import type { ModResponseDto, ProfileResponseDto } from '~/types/dto'
import { compareModNames } from '~/utils/sort'

export interface ProfileDraft {
  /** Mods in load order when in Custom mode; in Automatic mode the order is by file name. */
  mods: ModResponseDto[]
  manualMode: boolean
  groups: string[]
}

type MoveTarget = number | 'top' | 'bottom'

/**
 * The unsaved edits of the selected profile. Every edit on the Mods page goes here and
 * stays a draft (with undo/redo) until `save()`.
 */
export const useDraftStore = defineStore('draftStore', () => {
  const gameStore = useGameStore()
  const { toast } = useToast()

  const profileId = ref<Nullable<string>>(null)
  const baseline = ref<ProfileDraft>(emptyDraft())
  const working = ref<ProfileDraft>(emptyDraft())
  const isSaving = ref(false)

  const { undo, redo, commit, canUndo, canRedo } = useHistory(working)

  // ---- Load order

  const isAuto = computed(() => !working.value.manualMode)

  /** Mods in the order the game loads them. */
  const loadList = computed(() => isAuto.value
    ? autoOrder(working.value.mods)
    : working.value.mods)

  const positions = computed(() => new Map(loadList.value.map((mod, i) => [mod.name, i])))

  const enabledCount = computed(() => working.value.mods.filter(mod => mod.enabled).length)
  const totalCount = computed(() => working.value.mods.length)

  // ---- Problems

  const errors = useModErrors(
    () => ({
      mods: working.value.mods,
      positions: positions.value,
    }),
  )

  const issueCount = computed(() => errors.value.size)

  // ---- Dirty state

  const isDirty = computed(() => fingerprint(working.value) !== fingerprint(baseline.value))

  const changeCount = computed(() => {
    if (!isDirty.value)
      return 0

    const base = baseline.value
    const draft = working.value
    const before = new Map(base.mods.map((mod, i) => [
      mod.name,
      { enabled: mod.enabled, index: i },
    ]))
    const keepsOrder = draft.manualMode && base.manualMode
    let count = 0

    draft.mods.forEach((mod, i) => {
      const old = before.get(mod.name)
      if (!old)
        count++
      else if (old.enabled !== mod.enabled)
        count++
      else if (keepsOrder && old.index !== i)
        count++
    })
    const now = new Set(draft.mods.map(mod => mod.name))
    count += base.mods.filter(mod => !now.has(mod.name)).length
    if (base.manualMode !== draft.manualMode)
      count++
    if ([...base.groups].sort().join() !== [...draft.groups].sort().join())
      count++

    return Math.max(count, 1)
  })

  // ---- Sync with the selected profile

  watch(() => gameStore.getProfile, (profile) => {
    const next = fromProfile(profile)

    // Same profile reloaded (after a rename, a folder change…): keep unsaved edits,
    // refreshing what we know about each mod.
    if (profile && profile.id === profileId.value && isDirty.value) {
      working.value = rebase(baseline.value, working.value, next)
      baseline.value = next
      return
    }

    profileId.value = profile?.id ?? null
    baseline.value = next
    working.value = clone(next)
    commit()
  }, { immediate: true })

  // ---- Edits (each one is a single undo step)

  function edit(fn: (draft: ProfileDraft) => void) {
    const next = clone(working.value)
    fn(next)
    if (JSON.stringify(next) !== JSON.stringify(working.value))
      working.value = next
  }

  function setEnabled(name: string, enabled: boolean) {
    edit((draft) => {
      const mod = draft.mods.find(m => m.name === name)
      if (mod && mod.canEnable)
        mod.enabled = enabled
    })
  }

  function setAllEnabled(enabled: boolean) {
    edit((draft) => {
      for (const mod of draft.mods) {
        if (mod.canEnable)
          mod.enabled = enabled
      }
    })
  }

  function setMode(manualMode: boolean) {
    edit((draft) => {
      // Switching to Custom starts from the order the game uses today
      if (!draft.manualMode && manualMode)
        draft.mods = autoOrder(draft.mods)
      draft.manualMode = manualMode
    })
  }

  function move(name: string, target: MoveTarget) {
    edit((draft) => {
      if (!draft.manualMode)
        return
      const from = draft.mods.findIndex(m => m.name === name)
      if (from < 0)
        return
      const last = draft.mods.length - 1
      const to = target === 'top'
        ? 0
        : target === 'bottom'
          ? last
          : Math.max(0, Math.min(last, from + target))
      const [mod] = draft.mods.splice(from, 1)
      draft.mods.splice(to, 0, mod!)
    })
  }

  /** Puts `name` in the place `target` has now. */
  function moveTo(name: string, target: string) {
    if (name === target)
      return
    edit((draft) => {
      const from = draft.mods.findIndex(m => m.name === name)
      const to = draft.mods.findIndex(m => m.name === target)
      if (from < 0 || to < 0)
        return
      const [mod] = draft.mods.splice(from, 1)
      draft.mods.splice(to, 0, mod!)
    })
  }

  /** Replaces the whole load order (used by drag and drop). */
  function setOrder(names: string[]) {
    edit((draft) => {
      const byName = new Map(draft.mods.map(m => [m.name, m]))
      draft.mods = names.flatMap((name) => {
        const mod = byName.get(name)
        return mod
          ? [mod]
          : []
      })
    })
  }

  /** Adds installed packs at the end of the list. */
  function addMods(names: string[]) {
    edit((draft) => {
      for (const name of names) {
        if (draft.mods.some(m => m.name === name))
          continue
        const mod = newMod(name)
        if (mod)
          draft.mods.push(mod)
      }
    })
  }

  function removeMod(name: string) {
    edit((draft) => {
      draft.mods = draft.mods.filter(mod => mod.name !== name || !!mod.groups?.length)
    })
  }

  function linkGroup(groupId: string) {
    const group = gameStore.getGroups.find(g => g.id === groupId)
    if (!group)
      return
    edit((draft) => {
      if (!draft.groups.includes(groupId))
        draft.groups.push(groupId)
      for (const name of group.mods) {
        const existing = draft.mods.find(m => m.name === name)
        if (existing) {
          existing.groups = [
            ...new Set([
              ...(existing.groups ?? []),
              groupId,
            ]),
          ]
          continue
        }
        const mod = newMod(name, groupId)
        if (mod)
          draft.mods.push(mod)
      }
    })
  }

  function unlinkGroup(groupId: string) {
    edit((draft) => {
      draft.groups = draft.groups.filter(g => g !== groupId)
      // Like the backend: hand-added mods stay; a group's mod leaves with the last group
      // providing it (the backend keeps its state for when the group is linked again)
      draft.mods = draft.mods.filter((mod) => {
        if (!mod.groups?.includes(groupId))
          return true
        const rest = mod.groups.filter(g => g !== groupId)
        mod.groups = rest.length
          ? rest
          : null
        return mod.addedByUser || rest.length > 0
      })
    })
  }

  // ---- Save / discard

  async function save(message = staticTranslation('toasts.saved')) {
    const gameId = gameStore.selectedGame
    const id = profileId.value
    if (!gameId || !id || !isDirty.value)
      return

    const base = baseline.value
    const draft = clone(working.value)
    isSaving.value = true

    try {
      if ([...base.groups].sort().join() !== [...draft.groups].sort().join())
        await useTauriInvoke('set_groups_profile', { gameId, profileId: id, groups: draft.groups })
      if (base.manualMode !== draft.manualMode)
        await useTauriInvoke('toggle_manual_mode', { gameId, profileId: id })
      await useTauriInvoke('set_profile_mods', {
        gameId,
        profileId: id,
        mods: draft.mods.map((mod, i) => ({
          name: mod.name,
          enabled: mod.enabled,
          order: i + 1,
        })),
      })

      // The reload resets the draft to what was saved
      baseline.value = draft
      working.value = clone(draft)
      commit()
      await gameStore.fetchGame()
      toast(message)
    }
    catch (error) {
      console.error('Failed to save profile changes:', error)
      toast(staticTranslation('toasts.saveError'))
      throw error
    }
    finally {
      isSaving.value = false
    }
  }

  function discard() {
    working.value = clone(baseline.value)
    commit()
  }

  // ---- Helpers

  /** A mod entry for an installed pack, reusing what other profiles know about it (custom name, dependencies). */
  function newMod(name: string, groupId?: string): Nullable<ModResponseDto> {
    const known = gameStore.getProfiles.flatMap(p => p.mods).find(m => m.name === name)
    const pack = gameStore.getGameMods.find(p => p.name === name)
    if (!known && !pack)
      return null
    return {
      ...(known ?? {
        name,
        customName: null,
        path: pack?.path ?? null,
        canEnable: true,
        lastUpdated: pack?.lastUpdated ?? null,
        fromSteamWorkshop: pack?.fromSteamWorkshop ?? false,
        image: pack?.image ?? null,
        dependencies: null,
      }),
      canEnable: known?.canEnable ?? !!pack,
      // Mods a group brings in start off, as the backend does when linking
      enabled: !groupId && (known?.canEnable ?? !!pack),
      groups: groupId
        ? [groupId]
        : null,
      addedByUser: !groupId,
      order: null,
    }
  }

  return {
    profileId,
    working,
    baseline,
    isSaving,
    isAuto,
    loadList,
    positions,
    enabledCount,
    totalCount,
    errors,
    issueCount,
    isDirty,
    changeCount,
    canUndo,
    canRedo,
    undo,
    redo,
    setEnabled,
    setAllEnabled,
    setMode,
    move,
    moveTo,
    setOrder,
    addMods,
    removeMod,
    linkGroup,
    unlinkGroup,
    save,
    discard,
  }
})

function emptyDraft(): ProfileDraft {
  return { mods: [], manualMode: false, groups: [] }
}

/**
 * Re-applies the unsaved edits (`old` → `mine`) on top of a fresh copy of the profile,
 * so changes made elsewhere (Groups page, another profile action) aren't overwritten on save.
 */
function rebase(old: ProfileDraft, mine: ProfileDraft, fresh: ProfileDraft): ProfileDraft {
  const oldMods = new Map(old.mods.map(mod => [mod.name, mod]))
  const mineMods = new Map(mine.mods.map(mod => [mod.name, mod]))
  const freshMods = new Map(fresh.mods.map(mod => [mod.name, mod]))

  const mods: ModResponseDto[] = []
  // Keep my order for mods still around, then append what arrived meanwhile
  for (const mod of mine.mods) {
    const before = oldMods.get(mod.name)
    const now = freshMods.get(mod.name)
    if (!before) {
      // Added by me
      mods.push(now
        ? { ...now, enabled: mod.enabled }
        : mod)
    }
    else if (now) {
      // Kept: my on/off wins only if I changed it; group refs come from the backend
      mods.push({
        ...now,
        enabled: mod.enabled !== before.enabled
          ? mod.enabled
          : now.enabled,
      })
    }
    // else: removed elsewhere meanwhile
  }
  for (const mod of fresh.mods) {
    if (!mineMods.has(mod.name) && !oldMods.has(mod.name))
      mods.push({ ...mod })
  }

  const added = mine.groups.filter(g => !old.groups.includes(g))
  const removed = old.groups.filter(g => !mine.groups.includes(g))
  const groups = [
    ...fresh.groups.filter(g => !removed.includes(g)),
    ...added.filter(g => !fresh.groups.includes(g)),
  ]

  return {
    mods,
    manualMode: mine.manualMode !== old.manualMode
      ? mine.manualMode
      : fresh.manualMode,
    groups,
  }
}

function fromProfile(profile: Nullable<ProfileResponseDto>): ProfileDraft {
  if (!profile)
    return emptyDraft()
  return {
    mods: profile.mods.toSorted((a, b) => (a.order ?? 0) - (b.order ?? 0)).map(mod => ({ ...mod })),
    manualMode: profile.manualMode,
    groups: [...profile.groups],
  }
}

/** The order the game uses on its own: by file name. */
export function autoOrder<T extends { name: string }>(mods: T[]): T[] {
  return mods.toSorted((a, b) => compareModNames(a.name, b.name))
}

/** What counts as a change: membership, on/off, custom order, mode and linked groups. */
function fingerprint(draft: ProfileDraft): string {
  return JSON.stringify({
    mods: (draft.manualMode
      ? draft.mods
      : autoOrder(draft.mods)).map(mod => [mod.name, mod.enabled]),
    manualMode: draft.manualMode,
    groups: [...draft.groups].sort(),
  })
}

function clone<T>(value: T): T {
  return JSON.parse(JSON.stringify(toRaw(value))) as T
}
