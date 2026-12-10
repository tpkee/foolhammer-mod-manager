import type { ModResponseDto } from '~/types/dto'

const WORKSHOP_ID = /content[/\\]\d+[/\\](\d+)/

/** How mods are named and described across the app, following the "show file names" setting. */
export function useModDisplay() {
  const { t } = useI18n()
  const settingsStore = useSettingsStore()
  const gameStore = useGameStore()

  const showFileNames = computed(() => settingsStore.settings?.invertModNames ?? false)

  const customNames = computed(() => {
    const names = new Map<string, string>()
    for (const pack of gameStore.getGameMods) {
      if (pack.customName)
        names.set(pack.name, pack.customName)
    }
    for (const profile of gameStore.getProfiles) {
      for (const mod of profile.mods) {
        if (mod.customName)
          names.set(mod.name, mod.customName)
      }
    }
    return names
  })

  function customName(name: string, mod?: Pick<ModResponseDto, 'customName'>) {
    return mod?.customName ?? customNames.value.get(name) ?? null
  }

  /** Main label: the custom name, or the file name when the setting asks for it. */
  function title(name: string, mod?: Pick<ModResponseDto, 'customName'>) {
    const custom = customName(name, mod)
    return showFileNames.value
      ? name
      : (custom ?? name)
  }

  /** Secondary label: whichever name the title doesn't show. */
  function subtitle(name: string, mod?: Pick<ModResponseDto, 'customName'>) {
    const custom = customName(name, mod)
    return showFileNames.value
      ? (custom ?? '')
      : (custom
          ? name
          : '')
  }

  function source(mod: { fromSteamWorkshop?: Nullable<boolean> }) {
    return mod.fromSteamWorkshop
      ? 'Workshop'
      : 'Local'
  }

  /** `source()` as shown to the user. */
  function sourceLabel(mod: { fromSteamWorkshop?: Nullable<boolean> }) {
    return mod.fromSteamWorkshop
      ? t('mods.source.workshop')
      : t('mods.source.local')
  }

  function formatDate(value: Nullable<string>) {
    if (!value)
      return '—'
    const date = new Date(value)
    return Number.isNaN(date.getTime())
      ? '—'
      : date.toLocaleDateString('en-GB', { day: '2-digit', month: 'short', year: 'numeric' })
  }

  function workshopUrl(mod: { path?: Nullable<string>, fromSteamWorkshop?: Nullable<boolean> }) {
    const id = mod.fromSteamWorkshop
      ? mod.path?.match(WORKSHOP_ID)?.[1]
      : undefined
    return id
      ? `https://steamcommunity.com/sharedfiles/filedetails/?id=${id}`
      : null
  }

  return {
    showFileNames,
    customName,
    title,
    subtitle,
    source,
    sourceLabel,
    formatDate,
    workshopUrl,
  }
}
