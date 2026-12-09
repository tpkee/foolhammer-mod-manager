<template>
  <div ref="root" class="group" :class="{ 'drag-highlight': isDragSource }">
    <table-row :columns="columns">
      <template #order>
        <div class="flex items-center">
          <button
            ref="handle"
            type="button"
            class="drag-handle cursor-grab active:cursor-move overflow-hidden transition-all duration-300 ease-in-out"
            :class="canDrag ? 'max-w-8 opacity-100 mr-2.5' : 'max-w-0 opacity-0 pointer-events-none'"
            :disabled="!canDrag"
          >
            <IconMiReorder class="size-6" />
            <span class="sr-only">Drag</span>
          </button>
          <app-input
            v-if="canReorder"
            v-model="order"
            label="Order number"
            sr-only-label
            type="number"
            :min="1"
            class="w-20"
          />
          <strong v-else class="inline-flex items-center gap-1 tabular-nums text-gray-400">
            <span class="text-gray-600 text-xs select-none font-light" aria-hidden>#</span>{{ order }}
          </strong>
        </div>
      </template>

      <template #enabled>
        <app-tooltip :disabled="canEnable">
          <app-checkbox
            v-model="enabled"
            label="Is enabled?"
            sr-only-label
            :disabled="!canEnable"
          />
          <template #content>
            It's not possible to enable this mod, probably the file doesn't exist in the disk anymore
          </template>
        </app-tooltip>
      </template>

      <template #pack>
        <div class="flex items-center gap-2.5 min-w-0">
          <div class="size-9 shrink-0 rounded">
            <img v-if="getImage" :src="getImage" alt="" class="size-10 rounded-[inherit] object-contain">
            <div v-else class="size-[inherit] rounded-[inherit] bg-gray-700" />
          </div>
          <app-tooltip v-if="tooltipName" disable-underline class="flex-1 min-w-0">
            <p class="truncate">
              {{ displayName }}
            </p>
            <template #content>
              {{ tooltipName }}
            </template>
          </app-tooltip>
          <p v-else class="truncate" :title="displayName">
            {{ displayName }}
          </p>
        </div>
      </template>

      <template #lastUpdate>
        <span class="text-xs text-gray-400">
          <time v-if="getLastUpdate" :datetime="getLastUpdate">{{ getLastUpdate }}</time>
        </span>
      </template>

      <template #groups>
        <div v-if="groups && groups.length > 0" class="text-gray-400 text-xs">
          <span v-if="groups.length === 1">{{ groups.at(0) }}</span>
          <app-tooltip v-else disable-underline>
            <span>{{ groups.length }}</span>
            <template #content>
              <ul class="text-xs space-y-1 max-w-56">
                <li v-for="group in groups" :key="group" class="truncate">
                  {{ group }}
                </li>
              </ul>
            </template>
          </app-tooltip>
        </div>
      </template>

      <template #actions>
        <div class="flex items-center justify-end gap-1.5">
          <app-tooltip v-if="errors && errors.length > 0">
            <IconMiWarning class="size-5 shrink-0 text-red-400 align-middle block" />
            <template #content>
              <ul class="text-xs space-y-1 max-w-56 list-disc">
                <li
                  v-for="error in errors"
                  :key="error.type"
                  class="flex items-start gap-1.5"
                >
                  {{ error.message }}
                </li>
              </ul>
            </template>
          </app-tooltip>
          <app-options :options="getOptions" />
        </div>
      </template>
    </table-row>
    <div class="h-px mx-2.5 bg-gray-800 group-last:bg-transparent select-none" :aria-hidden="true" />
  </div>
</template>

<script lang="ts" setup>
import type { AppTableColumn } from '~/types/common/AppTable'
import { useSortable } from '@dnd-kit/vue/sortable'
import { convertFileSrc } from '@tauri-apps/api/core'

import IconMiClose from '~icons/mi/close'
import IconMiDelete from '~icons/mi/delete'
import IconMiEdit from '~icons/mi/edit'

const props = defineProps<{
  columns: AppTableColumn[]
  name: string
  customName?: Nullable<string>
  enabled: boolean
  order: Nullable<number>
  image?: Nullable<string>
  lastUpdated: Nullable<string>
  canEnable?: boolean
  canReorder?: boolean
  canDrag?: boolean
  index: number
  errors?: ModError[]
  groups?: string[]
}>()

const emit = defineEmits<{
  status: [value: boolean]
  order: [value: number]
  rename: []
  refresh: []
}>()

const order = defineModel<Nullable<number>>('order', { required: true })
const enabled = defineModel<Nullable<boolean>>('enabled', { default: false })

const gameStore = useGameStore()
const settingsStore = useSettingsStore()

const refRoot = useTemplateRef('root')
const refHandle = useTemplateRef('handle')

const { isDragSource } = useSortable({
  id: () => props.name,
  index: () => props.index,
  element: refRoot,
  handle: refHandle,
  disabled: () => !props.canDrag,
})

const invertNames = computed(() => settingsStore.settings?.invertModNames ?? false)

const displayName = computed(() => {
  if (!props.customName)
    return props.name
  return invertNames.value ? props.name : props.customName
})

const tooltipName = computed(() => {
  if (!props.customName)
    return null
  return invertNames.value ? props.customName : props.name
})

const getLastUpdate = computed(() => {
  if (!props.lastUpdated)
    return ''
  return new Date(props.lastUpdated).toLocaleDateString()
})

const getImage = computed(() => props.image
  ? convertFileSrc(props.image)
  : null)

const getOptions = computed(() => [
  {
    icon: IconMiEdit,
    label: 'Rename',
    callback: () => emit('rename'),
  },
  ...(props.customName
    ? [
        { icon: IconMiClose, label: 'Clear name', callback: clearCustomName },
      ]
    : []),
  { icon: IconMiDelete, label: 'Delete from profile', callback: deleteFromProfile },
])

async function clearCustomName() {
  try {
    await useTauriInvoke('rename_mod', {
      gameId: gameStore.selectedGame,
      name: props.name,
      customName: null,
    })
    await gameStore.fetchGame()
    emit('refresh')
  }
  catch (err) {
    console.error('Failed to clear mod custom name:', err)
  }
}

async function deleteFromProfile() {
  try {
    await useTauriInvoke('remove_profile_mods', {
      gameId: gameStore.selectedGame,
      profileId: gameStore.selectedProfile,
      mods: [props.name],
    })
    await gameStore.fetchGame()
    emit('refresh')
  }
  catch (err) {
    console.error('Failed to delete mod from profile:', err)
  }
}
</script>
