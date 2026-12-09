<template>
  <div class="space-y-2.5">
    <div class="flex items-end gap-2.5 w-full">
      <app-input v-model="filters.search" placeholder="Search by pack or name..." class="w-full" label="Search" />
      <div class="flex items-end gap-2.5">
        <app-select v-model="filters.sortBy" :options="sortOptions" label="Sort by" />
        <app-select v-model="filters.sortOrder" :options="orderOptions" label="Order " />
        <app-dropdown>
          <template #trigger="{ toggle }">
            <div>
              <app-button variant="secondary" @click="toggle">
                <span class="sr-only">Menu</span>
                <IconMiMenu class="size-5 align-middle block" />
              </app-button>
            </div>
          </template>
          <template #default="{ close }">
            <div class="py-1.5 min-w-48">
              <button
                v-if="refModalMod"
                v-show="getMissingMods.length"
                class="flex w-full items-center gap-2.5 px-3 py-2 text-sm text-left rounded hover:bg-gray-700 transition-colors cursor-pointer"
                @click="refModalMod.open(); close()"
              >
                <IconMiAdd class="size-4 shrink-0" />
                Add mods to profile
              </button>
              <button
                class="flex w-full items-center gap-2.5 px-3 py-2 text-sm text-left rounded hover:bg-gray-700 transition-colors cursor-pointer"
                @click="toggleAllMods(); close()"
              >
                <IconMiCheck v-if="!allModsEnabled" class="size-4 shrink-0" />
                <IconMiClose v-else class="size-4 shrink-0" />
                {{ allModsEnabled ? 'Disable' : 'Enable' }} all mods
              </button>
              <button
                v-if="profile"
                class="flex w-full items-center gap-2.5 px-3 py-2 text-sm text-left rounded hover:bg-gray-700 transition-colors cursor-pointer"
                @click="refModalProfileGroups?.open(); close()"
              >
                <IconMiFolder class="size-4 shrink-0" />
                Manage profile groups
              </button>
              <div class="my-1 mx-2 h-px bg-gray-700" />
              <button
                class="flex w-full items-center gap-2.5 px-3 py-2 text-sm text-left rounded transition-colors cursor-pointer disabled:opacity-50 disabled:cursor-not-allowed"
                :class="profile?.manualMode ? 'text-red-400 hover:bg-red-950' : 'hover:bg-gray-700'"
                :disabled="isTogglingManualMode"
                @click="toggleManualMode(); close()"
              >
                <app-spinner v-if="isTogglingManualMode" class="size-4 shrink-0 animate-spin" />
                <IconMiEdit v-else class="size-4 shrink-0" />
                {{ profile?.manualMode ? 'Disable' : 'Enable' }} manual mode
              </button>
              <div class="my-1 mx-2 h-px bg-gray-700" />
              <div class="px-3 py-2 ">
                <app-checkbox
                  v-model="invertNames"
                  label="Show pack name instead of custom name"
                />
              </div>
            </div>
          </template>
        </app-dropdown>
      </div>
    </div>

    <DragDropProvider @drag-start="onDragStart" @drag-end="onDragEnd">
      <app-table
        ref="table"
        v-model:sorting="sorting"
        v-model:global-filter="filters.search"
        :loading="loading"
        :data="tableData"
        :get-row-id="getRowId"
        :global-filter-fn="searchMods"
      >
        <app-table-column
          id="order"
          header="Order"
          sort-fn="basic"
          sortable
          :span="isDragEnabled ? 2 : 1"
          :header-class="isDragEnabled ? 'pl-11.5' : ''"
        >
          <template #default="{ row }: { row: ModResponseDto }">
            {{ row.order ?? 0 }}
          </template>
        </app-table-column>
        <app-table-column id="enabled" header="Enabled?" :span="1" />
        <app-table-column
          id="name"
          header="Name"
          :sort-fn="sortByName"
          sortable
          :hidden="invertNames"
          :span="5"
        >
          <template #default="{ row }">
            {{ getDisplayName(row) }}
          </template>
        </app-table-column>
        <app-table-column
          id="pack"
          header="Pack"
          :sort-fn="sortByPack"
          sortable
          searchable
          :hidden="!invertNames"
          :span="5"
        >
          <template #default="{ row }">
            {{ getPackName(row) }}
          </template>
        </app-table-column>
        <app-table-column
          id="lastUpdate"
          header="Last update"
          :sort-fn="sortByLastUpdate"
          sortable
          :span="3"
        >
          <template #default="{ row }">
            {{ row.lastUpdated }}
          </template>
        </app-table-column>
        <app-table-column id="groups" header="Groups" :span="1" />
        <app-table-column id="actions" :span="1" />

        <template #row="{ row, index }">
          <item-mod
            v-model:order="row.original.order"
            v-model:enabled="row.original.enabled!"
            :row="row"
            :index="index"
            :name="row.original.name!"
            :custom-name="row.original.customName"
            :last-updated="row.original.lastUpdated"
            :image="row.original.image"
            :can-enable="row.original.canEnable"
            :can-reorder="row.original.canEnable && profile?.manualMode"
            :can-drag="isDragEnabled"
            :errors="getModErrors.get(row.original.name!) ?? []"
            :groups="getModGroups.get(row.original.name!) ?? []"
            @status="changeStatus(row.original.name!, $event)"
            @order="changeOrder(row.original.name!, $event)"
            @rename="openRenameMod(row.original)"
            @refresh="emit('refresh')"
          />
        </template>
      </app-table>
    </DragDropProvider>
  </div>

  <modal-profile-groups
    v-if="profile"
    ref="modalProfileGroups"
    :game-id="gameId"
    :profile="profile"
  />

  <modal-rename-mod
    v-if="renameTarget"
    ref="modalRenameMod"
    :game-id="gameId"
    :name="renameTarget.name!"
    :current-custom-name="renameTarget.customName"
    @save="emit('refresh')"
  />

  <!-- TODO: when adding new mods ask for confirmation if there are edits, and allow the user to undo/save em before proceedin -->
  <modal-mod
    ref="modalMod"
    :mods="getMissingMods"
    :loading="isAddingMods"
    @save="onAddMods"
  />

  <mods-edit-bar
    :visible="hasEdits"
    :can-undo="canUndo"
    :can-redo="canRedo"
    :loading="isSaving"

    @cancel="cancel()"
    @save="saveEdits"
    @undo="undo()"
    @redo="redo()"
  />
</template>

<script lang="ts" setup>
import type { DragEndEvent } from '@dnd-kit/vue'
import type { FilterFn, SortFn, SortingState } from '@tanstack/vue-table'
import type { ModResponseDto, ProfileResponseDto } from '~/types/dto'
import type { AppTableFeatures } from '~/utils/table'
import { arrayMove } from '@dnd-kit/helpers'
import { DragDropProvider } from '@dnd-kit/vue'
import { isSortable } from '@dnd-kit/vue/sortable'
import { compareModNames, moveWithinSubset } from '~/utils/sort'

// Props
const props = defineProps<{
  gameId: string
  list: ModResponseDto[]
  loading?: boolean
  profile: Nullable<ProfileResponseDto>
}>()

// Emits
const emit = defineEmits<{ refresh: [] }>()

const SPACE_PATTERN = / /g

// Store
const gameStore = useGameStore()
const settingsStore = useSettingsStore()

const invertNames = computed({
  get: () => settingsStore.settings?.invertModNames ?? false,
  set: value => updateInvertModNames(value),
})

async function updateInvertModNames(value: boolean) {
  const previous = settingsStore.settings?.invertModNames ?? false
  settingsStore.setSettings({ ...settingsStore.settings, invertModNames: value })
  try {
    await useTauriInvoke('set_invert_mod_names', { invert: value })
  }
  catch (error) {
    console.error('Failed to update invert mod names setting:', error)
    settingsStore.setSettings({ ...settingsStore.settings, invertModNames: previous })
  }
}

// Template refs
const refModalMod = useTemplateRef('modalMod')
const refModalProfileGroups = useTemplateRef('modalProfileGroups')
const refModalRenameMod = useTemplateRef('modalRenameMod')
const refTable = useTemplateRef('table')

// Non-reactive state
const sortOptions = [
  { value: 'order', label: 'Order' },
  { value: 'name', label: 'Name' },
  { value: 'pack', label: 'Pack' },
  { value: 'lastUpdate', label: 'Last update' },
]
const orderOptions = [
  { value: 'asc', label: 'Asc' },
  { value: 'desc', label: 'Desc' },
]
const searchMods: FilterFn<AppTableFeatures, ModResponseDto> = (row, _columnId, filterValue: string) => {
  const search = String(filterValue ?? '').toLowerCase()
  const haystacks = [row.original.name?.toLowerCase() ?? '']
  if (row.original.customName)
    haystacks.push(row.original.customName.toLowerCase())
  return haystacks.some(h => h.includes(search.replace(SPACE_PATTERN, '_')) || h.includes(search))
}

// Reactive state
const filters = ref({ search: '', sortBy: 'order', sortOrder: 'asc' })
const tableData = shallowRef<ModResponseDto[]>([])
const localList = ref<ModResponseDto[]>([])
const renameTarget = ref<Nullable<ModResponseDto>>(null)
const isSaving = ref(false)
const isTogglingManualMode = ref(false)
const isAddingMods = ref(false)
const { snapshots, undo, redo, commit, cancel, canUndo, canRedo } = useHistory(localList)

// Computed
const hasEdits = computed(() => snapshots.value.length > 1)
const allModsEnabled = computed(() => localList.value.every(mod => mod.enabled))
const isDragEnabled = computed(() => !!(props.profile?.manualMode) && filters.value.sortBy === 'order')
const sorting = computed<SortingState>({
  get: () => [
    { id: filters.value.sortBy, desc: filters.value.sortOrder === 'desc' },
  ],
  set: ([sort]) => {
    if (!sort)
      return
    filters.value.sortBy = sort.id
    filters.value.sortOrder = sort.desc ? 'desc' : 'asc'
  },
})
const getMissingMods = computed(() => {
  const profileModNames = new Set(localList.value.flatMap(mod => mod.name
    ? [mod.name]
    : []))
  return gameStore.getGameMods.filter(mod => mod.name && !profileModNames.has(mod.name))
})
const getModErrors = useModErrors(localList)
const getModGroups = computed(() => {
  const map = new Map<string, string[]>()
  for (const group of gameStore.getGroups) {
    if (!group.name || !group.mods)
      continue
    for (const modName of group.mods) {
      if (!modName)
        continue
      const existing = map.get(modName) ?? []
      existing.push(group.name)
      map.set(modName, existing)
    }
  }
  return map
})

// Watchers
watch(() => props.list, (value) => {
  localList.value = value.map(m => ({ ...m }))
  commit()
}, { immediate: true, deep: true })

// New array on every deep change so TanStack re-sorts/re-filters after in-place edits (order, enabled).
watch(localList, (value) => {
  tableData.value = value.filter(m => m.name)
}, { immediate: true, deep: true })

// Functions
async function toggleManualMode() {
  isTogglingManualMode.value = true
  try {
    await useTauriInvoke('toggle_manual_mode', { profileId: props.profile!.id, gameId: props.gameId })
    await gameStore.fetchGame()
  }
  catch (error) {
    console.error('Failed to toggle manual mode:', error)
  }
  finally {
    isTogglingManualMode.value = false
  }
}

function openRenameMod(mod: ModResponseDto) {
  renameTarget.value = mod
  nextTick(() => refModalRenameMod.value?.open())
}

function toggleAllMods() {
  const toggle = !localList.value.every(mod => mod.enabled)
  localList.value.forEach((mod: ModResponseDto) => {
    mod.enabled = toggle
  })
}

async function saveEdits() {
  isSaving.value = true
  try {
    await useTauriInvoke('set_profile_mods', { mods: localList.value, profileId: props.profile!.id, gameId: props.gameId })
    commit()
    await gameStore.fetchGame()
  }
  catch (error) {
    console.error('Failed to save edits:', error)
  }
  finally {
    isSaving.value = false
  }
}

async function onAddMods(mods: string[]) {
  isAddingMods.value = true
  try {
    await useTauriInvoke('add_profile_mods', {
      profileId: props.profile!.id,
      gameId: props.gameId,
      mods: mods.map(name => ({ name, order: null, enabled: true })),
    })
    await gameStore.fetchGame()
    refModalMod.value?.close()
  }
  catch (error) {
    console.error('Failed to add mods:', error)
  }
  finally {
    isAddingMods.value = false
  }
}

function changeStatus(name: string, value: boolean) {
  const mod = localList.value.find((m: ModResponseDto) => m.name === name)
  if (mod)
    mod.enabled = value
}

function changeOrder(name: string, value: number) {
  const mod = localList.value.find((m: ModResponseDto) => m.name === name)
  if (mod)
    mod.order = value
}

function getRowId(mod: ModResponseDto) {
  return mod.name!
}

// Column comparators (sort ascending; TanStack reverses for desc)
type ModSortFn = SortFn<AppTableFeatures, ModResponseDto>

function getDisplayName(mod: ModResponseDto) {
  return mod.customName ?? mod.name ?? ''
}

function getPackName(mod: ModResponseDto) {
  return mod.name ?? ''
}

const sortByName: ModSortFn = (a, b) => getDisplayName(a.original).localeCompare(getDisplayName(b.original))

const sortByPack: ModSortFn = (a, b) => compareModNames(getPackName(a.original), getPackName(b.original))

const sortByLastUpdate: ModSortFn = (a, b) => {
  if (!a.original.lastUpdated || !b.original.lastUpdated)
    return 0
  return new Date(a.original.lastUpdated).getTime() - new Date(b.original.lastUpdated).getTime()
}

function onDragStart() {
  document.body.classList.add('is-dragging')
}

function onDragEnd(event: DragEndEvent) {
  document.body.classList.remove('is-dragging')

  const { source } = event.operation
  if (event.canceled || !isSortable(source) || source.initialIndex === source.index)
    return

  const moved = String(source.id)
  // Visible rows in display order, after the move.
  const displayed = refTable.value?.table.getRowModel().rows.map(r => r.original.name!) ?? []
  const visible = arrayMove(displayed, source.initialIndex, source.index)
  // Normalize the visible rows to ascending order.
  const visibleAsc = filters.value.sortOrder === 'desc'
    ? visible.toReversed()
    : visible
  const fullAsc = localList.value
    .toSorted((a, b) => (a.order ?? 0) - (b.order ?? 0))
    .map(m => m.name!)

  const byName = new Map(localList.value.map(m => [m.name!, m]))
  moveWithinSubset(fullAsc, visibleAsc, moved).forEach((name, i) => {
    const mod = byName.get(name)
    if (mod)
      mod.order = i + 1
  })
}
</script>

<style>
.drag-highlight {
  box-shadow: inset 2px 0 0 var(--color-purple-600);
}

.is-dragging,
.is-dragging * {
  cursor: grabbing !important;
}

.is-dragging input,
.is-dragging button,
.is-dragging label,
.is-dragging a,
.is-dragging [role='checkbox'] {
  pointer-events: none;
  user-select: none;
}
</style>
