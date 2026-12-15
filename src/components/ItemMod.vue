<template>
  <table-row
    ref="root"
    :row="row"
    role="row"
    tabindex="-1"
    :class="{
      'opacity-45': isDragSource,
      'shadow-[inset_0_2px_0_#A78BFA]': isDropTarget,
    }"
  >
    <template #load>
      <span class="flex items-center gap-1 text-[13px] text-muted-2 tabular-nums">
        <button
          v-if="canReorder"
          ref="handle"
          type="button"
          class="cursor-grab -ml-1 p-0.5 rounded hover:bg-hover"
          :aria-label="$t('modItem.dragLabel', { name: title })"
          :title="$t('modItem.dragTitle')"
          @keydown="onKeyDown"
        >
          <svg aria-hidden="true" width="14" height="14" viewBox="0 0 24 24" fill="#6B7380"><circle cx="9" cy="6" r="1.6" /><circle cx="15" cy="6" r="1.6" /><circle cx="9" cy="12" r="1.6" /><circle cx="15" cy="12" r="1.6" /><circle cx="9" cy="18" r="1.6" /><circle cx="15" cy="18" r="1.6" /></svg>
        </button>
        {{ position }}
      </span>
    </template>

    <template #enabled>
      <app-checkbox
        :model-value="mod.enabled"
        :label="mod.enabled ? $t('modItem.turnOff', { name: title }) : $t('modItem.turnOn', { name: title })"
        sr-only-label
        :disabled="!mod.canEnable"
        @update:model-value="draft.setEnabled(mod.name, !mod.enabled)"
      />
    </template>

    <template #name>
      <div class="w-full min-w-0 py-0.5 flex items-center justify-between gap-2.5">
        <span class="min-w-0 flex flex-col gap-0.5">
          <span
            class="font-medium truncate"
            :class="[
              mod.enabled ? 'text-fg' : 'text-muted-2',
              display.showFileNames.value ? 'font-mono text-[13px]' : '',
            ]"
          >{{ title }}</span>
          <span
            v-if="subtitle"
            class="text-xs text-faint truncate"
            :class="{ 'font-mono': !display.showFileNames.value }"
          >{{ subtitle }}</span>
        </span>
        <app-tooltip v-if="errors.length" side="top">
          <span role="img" :aria-label="errorsLabel" class="inline-flex shrink-0 text-danger">
            <IconMiWarning class="size-4" />
          </span>
          <template #content>
            <span class="font-mono">{{ errors.map(e => e.pack).join(', ') }}</span>
          </template>
        </app-tooltip>
      </div>
    </template>

    <template #source>
      <span class="text-xs text-muted">{{ display.sourceLabel(mod) }}</span>
    </template>

    <template #updated>
      <span class="text-xs text-muted">{{ display.formatDate(mod.lastUpdated) }}</span>
    </template>

    <template #groups>
      <span class="block text-xs text-muted truncate" :title="groupLabel">{{ groupLabel }}</span>
    </template>

    <template #actions>
      <div class="flex justify-end">
        <app-options :options="options" :label="$t('common.actionsFor', { name: title })" />
      </div>
    </template>
  </table-row>
</template>

<script lang="ts" setup>
import type { ComponentPublicInstance } from 'vue'
import type { AppOption } from '~/components/app/AppOptions.vue'
import type { ModResponseDto } from '~/types/dto'
import type { AppRow } from '~/utils/table'
import { useSortable } from '@dnd-kit/vue/sortable'
import { openUrl } from '@tauri-apps/plugin-opener'

const props = defineProps<{
  row: AppRow<ModResponseDto>
  index: number
  position: number
  canReorder: boolean
  errors: ModError[]
  groups: { id: string, name: string }[]
}>()

const emit = defineEmits<{
  rename: []
}>()

const { t } = useI18n()
const gameStore = useGameStore()
const draft = useDraftStore()
const display = useModDisplay()
const { toast } = useToast()

const refRoot = useTemplateRef<ComponentPublicInstance>('root')
const refHandle = useTemplateRef('handle')

const { isDragSource, isDropTarget } = useSortable({
  id: () => props.row.original.name,
  index: () => props.index,
  element: refRoot,
  handle: refHandle,
  disabled: () => !props.canReorder,
})

const mod = computed(() => props.row.original)
const title = computed(() => display.title(mod.value.name, mod.value))
const subtitle = computed(() => display.subtitle(mod.value.name, mod.value))
const groupLabel = computed(() => props.groups.length
  ? props.groups.map(g => g.name).join(', ')
  : '—')
const errorsLabel = computed(() => props.errors.map(e => `${e.label}: ${e.pack}`).join('; '))

const options = computed<AppOption[]>(() => {
  const custom = display.customName(mod.value.name, mod.value)
  const url = display.workshopUrl(mod.value)

  return [
    {
      label: t('common.renameEllipsis'),
      callback: () => emit('rename'),
    },
    {
      label: t('modItem.menu.resetName'),
      hide: !custom,
      callback: resetName,
    },
    {
      label: t('modItem.menu.moveTop'),
      hide: !props.canReorder,
      callback: () => draft.move(mod.value.name, 'top'),
    },
    {
      label: t('modItem.menu.moveBottom'),
      hide: !props.canReorder,
      callback: () => draft.move(mod.value.name, 'bottom'),
    },
    {
      label: t('modItem.menu.openWorkshop'),
      hide: !url,
      callback: () => openWorkshop(url!),
    },
    {
      label: t('modItem.menu.remove'),
      hide: !!mod.value.groups?.length,
      danger: true,
      callback: () => draft.removeMod(mod.value.name),
    },
  ]
})

function onKeyDown(event: KeyboardEvent) {
  if (!props.canReorder || !event.altKey || (event.key !== 'ArrowUp' && event.key !== 'ArrowDown'))
    return
  event.preventDefault()
  draft.move(mod.value.name, event.key === 'ArrowUp'
    ? -1
    : 1)
  // Keep focus on the moved row once it re-renders
  const target = event.currentTarget as HTMLElement
  nextTick(() => target.focus())
}

async function resetName() {
  try {
    await useTauriInvoke('rename_mod', { gameId: gameStore.selectedGame, name: mod.value.name, customName: null })
    await gameStore.fetchGame()
  }
  catch (error) {
    console.error('Failed to reset the mod name:', error)
    toast(t('modItem.errors.resetName'))
  }
}

async function openWorkshop(url: string) {
  try {
    await openUrl(url)
  }
  catch (error) {
    console.error('Failed to open the Workshop page:', error)
    toast(t('modItem.errors.openWorkshop'))
  }
}
</script>
