<template>
  <DragDropProvider @drag-start="onDragStart" @drag-end="onDragEnd">
    <app-table
      v-model:sorting="sorting"
      :loading="loading"
      :data="rows"
      :get-row-id="getRowId"
    >
      <app-table-column id="load" header="#" sort-fn="basic" sortable width="71px">
        <template #default="{ row }: { row: Mod }">
          {{ (draft.positions.get(row.name) ?? 0) + 1 }}
        </template>
      </app-table-column>

      <app-table-column id="enabled" width="30px">
        <template #header>
          <app-checkbox
            :model-value="allOn"
            :label="$t('mods.table.toggleAll')"
            sr-only-label
            :disabled="!draft.totalCount"
            @update:model-value="draft.setAllEnabled(!allOn)"
          />
        </template>
      </app-table-column>

      <app-table-column id="name" :sort-fn="sortByName" sortable>
        <template #header="{ column }">
          <span class="flex items-center gap-0.5">
            <button
              type="button"
              class="-ml-1.5 px-1.5 py-1 rounded-md hover:bg-hover inline-flex items-center gap-1"
              :class="column.getIsSorted() ? 'text-fg font-semibold' : 'text-muted-2'"
              @click="column.toggleSorting()"
            >
              {{ display.showFileNames.value ? $t('mods.table.fileName') : $t('mods.table.name') }}
              <IconMiArrowUp v-if="column.getIsSorted() === 'asc'" aria-hidden="true" class="size-3.5" />
              <IconMiArrowDown v-else-if="column.getIsSorted() === 'desc'" aria-hidden="true" class="size-3.5" />
            </button>
            <DropdownMenuRoot>
              <DropdownMenuTrigger
                :aria-label="$t('mods.filters.status')"
                class="size-6 rounded-md grid place-items-center hover:bg-hover"
                :class="filters.status !== 'all' ? 'text-accent-fg bg-accent-bg' : 'text-muted-2'"
              >
                <svg aria-hidden="true" width="13" height="13" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.2" stroke-linecap="round" stroke-linejoin="round"><path d="M3 5h18l-7 8v6l-4-2v-4z" /></svg>
              </DropdownMenuTrigger>
              <DropdownMenuPortal>
                <DropdownMenuContent
                  class="z-50 min-w-[200px] p-1.5 bg-menu border border-line-3 rounded-[10px] shadow-menu text-[13px] text-fg animate-fade"
                  :side-offset="6"
                  align="start"
                >
                  <DropdownMenuRadioGroup v-model="filters.status">
                    <DropdownMenuRadioItem
                      v-for="option in statusOptions"
                      :key="option.value"
                      :value="option.value"
                      class="flex gap-2 px-2.5 py-[7px] rounded-md outline-none cursor-pointer data-highlighted:bg-hover"
                    >
                      <span class="w-3.5 text-accent-fg">
                        <DropdownMenuItemIndicator>✓</DropdownMenuItemIndicator>
                      </span>
                      <span class="flex-1">{{ option.label }}</span>
                      <span class="text-muted-2">{{ option.count }}</span>
                    </DropdownMenuRadioItem>
                  </DropdownMenuRadioGroup>
                </DropdownMenuContent>
              </DropdownMenuPortal>
            </DropdownMenuRoot>
          </span>
        </template>
        <template #default="{ row }">
          {{ display.showFileNames.value ? row.name : display.title(row.name, row) }}
        </template>
      </app-table-column>

      <app-table-column id="source" :header="$t('mods.table.source')" width="90px" />

      <app-table-column id="updated" :header="$t('mods.table.updated')" :sort-fn="sortByUpdated" sortable width="110px" />

      <app-table-column id="groups" :header="$t('mods.table.groups')" width="140px" />

      <app-table-column id="actions" width="49px" />

      <template #filters>
        <th class="py-1.5 px-[5px] pl-3.5 font-normal">
          <label class="sr-only" for="filter-position">{{ $t('mods.filters.position') }}</label>
          <input
            id="filter-position"
            v-model="filters.position"
            autocorrect="off"
            autocapitalize="off"
            spellcheck="false"
            type="search"
            inputmode="numeric"
            placeholder="#"
            class="w-full min-w-0 bg-bg border border-field rounded-[7px] px-1.5 py-1 text-xs tabular-nums outline-none focus:border-accent"
            @input="filters.position = filters.position.replace(/\D/g, '')"
          >
        </th>
        <th class="px-[5px]" />
        <th class="py-1.5 px-[5px] font-normal">
          <label class="flex items-center gap-1.5 px-2 border border-field rounded-[7px] bg-bg focus-within:border-accent">
            <svg aria-hidden="true" width="13" height="13" viewBox="0 0 24 24" fill="none" stroke="#8A93A1" stroke-width="2" stroke-linecap="round"><circle cx="11" cy="11" r="7" /><path d="m20 20-3.5-3.5" /></svg>
            <span class="sr-only">{{ $t('mods.filters.queryLabel') }}</span>
            <input
              v-model="filters.query"
              autocorrect="off"
              autocapitalize="off"
              spellcheck="false"
              type="search"
              :placeholder="$t('mods.filters.queryPlaceholder')"
              class="flex-1 min-w-0 bg-transparent border-0 py-[5px] text-xs text-fg outline-none placeholder:text-faint"
            >
          </label>
        </th>
        <th class="py-1.5 px-[5px] font-normal">
          <app-select
            v-model="filters.source"
            :label="$t('mods.filters.source')"
            sr-only-label
            :options="sourceOptions"
            :class="{ '[&_button]:border-accent [&_button]:text-accent-pale': filters.source !== 'all' }"
          />
        </th>
        <th class="py-1.5 px-[5px] font-normal">
          <PopoverRoot>
            <PopoverTrigger
              :aria-label="$t('mods.filters.date')"
              class="w-full flex items-center gap-1 px-1.5 py-1 border rounded-[7px] bg-bg text-xs text-left"
              :class="hasDateFilter ? 'border-accent text-accent-pale' : 'border-field text-fg-2'"
            >
              <svg aria-hidden="true" width="12" height="12" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" class="shrink-0"><rect x="3" y="5" width="18" height="16" rx="2" /><path d="M3 10h18M8 3v4M16 3v4" /></svg>
              <span class="flex-1 min-w-0 truncate">{{ dateLabel }}</span>
            </PopoverTrigger>
            <PopoverPortal>
              <PopoverContent
                :aria-label="$t('mods.filters.updatedBetween')"
                class="z-50 w-[260px] p-3 bg-menu border border-line-3 rounded-[10px] shadow-menu text-[13px] flex flex-col gap-2.5 animate-fade"
                :side-offset="4"
                align="start"
              >
                <span class="font-semibold">{{ $t('mods.filters.updatedBetween') }}</span>
                <div class="grid grid-cols-2 gap-2">
                  <label class="flex flex-col gap-1 text-xs text-muted-2">{{ $t('mods.filters.from') }}
                    <input v-model="filters.dateFrom" type="date" :max="filters.dateTo || undefined" class="min-w-0 bg-bg border border-field rounded-[7px] px-1.5 py-[5px] text-xs text-fg">
                  </label>
                  <label class="flex flex-col gap-1 text-xs text-muted-2">{{ $t('mods.filters.to') }}
                    <input v-model="filters.dateTo" type="date" :min="filters.dateFrom || undefined" class="min-w-0 bg-bg border border-field rounded-[7px] px-1.5 py-[5px] text-xs text-fg">
                  </label>
                </div>
                <div class="flex flex-wrap gap-1.5">
                  <button
                    v-for="days in [7, 30, 90]"
                    :key="days"
                    type="button"
                    class="px-2.5 py-1 border border-line-3 rounded-full text-xs hover:bg-hover"
                    @click="setLastDays(days)"
                  >
                    {{ $t('mods.filters.lastDays', { days }) }}
                  </button>
                </div>
                <div class="flex justify-between gap-2 border-t border-line-2 pt-2.5">
                  <button type="button" class="px-2.5 py-[5px] rounded-md text-xs text-accent-fg hover:bg-hover" @click="filters.dateFrom = ''; filters.dateTo = ''">
                    {{ $t('common.clear') }}
                  </button>
                  <PopoverClose class="px-3 py-[5px] rounded-md bg-accent text-white text-xs font-semibold hover:brightness-112">
                    {{ $t('common.done') }}
                  </PopoverClose>
                </div>
              </PopoverContent>
            </PopoverPortal>
          </PopoverRoot>
        </th>
        <th class="py-1.5 px-[5px] font-normal">
          <PopoverRoot>
            <PopoverTrigger
              :aria-label="$t('mods.filters.groups')"
              class="w-full flex items-center gap-1 pl-2 pr-1.5 py-1 border rounded-[7px] bg-bg text-xs text-left"
              :class="filters.groups.length ? 'border-accent text-accent-pale' : 'border-field text-fg-2'"
            >
              <span class="flex-1 min-w-0 truncate">{{ groupLabel }}</span>
              <IconMiChevronDown class="size-3 shrink-0" />
            </PopoverTrigger>
            <PopoverPortal>
              <PopoverContent
                class="z-50 w-[220px] p-1.5 bg-menu border border-line-3 rounded-[10px] shadow-menu text-[13px] animate-fade"
                :side-offset="4"
                align="end"
              >
                <input
                  v-model="groupQuery"
                  autocorrect="off"
                  autocapitalize="off"
                  spellcheck="false"
                  type="search"
                  :aria-label="$t('mods.filters.searchGroups')"
                  :placeholder="$t('mods.filters.searchGroups')"
                  class="w-full mb-1 bg-bg border border-field rounded-lg px-2 py-1.5 text-xs outline-none focus:border-accent"
                >
                <div class="max-h-64 overflow-y-auto">
                  <app-checkbox
                    v-for="option in groupOptions"
                    :key="option.id"
                    v-model="filters.groups"
                    :value="option.id"
                    class="px-2 py-1.5 rounded-md hover:bg-row-hover"
                  >
                    <template #label>
                      <span class="flex-1">{{ option.label }}</span>
                      <span class="text-xs text-muted-2">{{ option.count }}</span>
                    </template>
                  </app-checkbox>
                </div>
                <button
                  v-if="filters.groups.length"
                  type="button"
                  class="w-full mt-1 px-2 py-1.5 border-t border-line-2 text-left text-xs text-accent-fg hover:bg-hover"
                  @click="filters.groups = []"
                >
                  {{ $t('mods.filters.clearSelection') }}
                </button>
              </PopoverContent>
            </PopoverPortal>
          </PopoverRoot>
        </th>
        <th class="pr-3.5" />
      </template>

      <template #row="{ row, index }">
        <item-mod
          :row="row"
          :index="index"
          :position="(draft.positions.get(row.original.name) ?? 0) + 1"
          :can-reorder="canReorder"
          :errors="draft.errors.get(row.original.name) ?? []"
          :groups="getModGroups.get(row.original.name) ?? []"
          @rename="openRename(row.original.name)"
        />
      </template>

      <template #empty>
        <p class="m-0 mb-3">
          {{ draft.totalCount ? $t('mods.table.noMatch') : $t('mods.table.empty') }}
        </p>
        <app-button variant="secondary" size="sm" @click="draft.totalCount ? clearFilters() : emit('addMods')">
          {{ draft.totalCount ? $t('mods.table.clearFilters') : $t('mods.addMods') }}
        </app-button>
      </template>
    </app-table>

    <dialog-rename-mod v-model:open="renaming" :mod="renamingMod" />
  </DragDropProvider>
</template>

<script lang="ts" setup>
import type { DragEndEvent } from '@dnd-kit/vue'
import type { SortFn, SortingState } from '@tanstack/vue-table'
import type { Mod } from '~/types/mods'
import type { AppTableFeatures } from '~/utils/table'
import { arrayMove } from '@dnd-kit/helpers'
import { DragDropProvider } from '@dnd-kit/vue'
import { isSortable } from '@dnd-kit/vue/sortable'
import { compareModNames } from '~/utils/sort'

export interface ModFilters {
  status: 'all' | 'on' | 'off' | 'issues'
  position: string
  query: string
  source: 'all' | 'Workshop' | 'Local'
  dateFrom: string
  dateTo: string
  /** Group ids, or `none` for mods in no group. */
  groups: string[]
}

defineProps<{
  loading?: boolean
}>()

const emit = defineEmits<{
  addMods: []
}>()

const filters = defineModel<ModFilters>('filters', { required: true })
const sorting = defineModel<SortingState>('sorting', { required: true })

const renaming = ref(false)
const renamingMod = ref('')

function openRename(mod: string) {
  renamingMod.value = mod
  renaming.value = true
}

const SPACE_PATTERN = / /g

const { t } = useI18n()

// Stores
const currentGame = useCurrentGameStore()
const draft = useDraftStore()
const display = useModDisplay()

// Reactive state
const groupQuery = ref('')

const sourceOptions = computed(() => [
  {
    value: 'all',
    label: t('mods.filters.any'),
  },
  {
    value: 'Workshop',
    label: t('mods.source.workshop'),
  },
  {
    value: 'Local',
    label: t('mods.source.local'),
  },
])

// Computed
const allOn = computed(() => draft.totalCount > 0 && draft.working.mods.every(mod => mod.enabled || !mod.canEnable))

/** Groups linked to the profile being edited; others don't affect it. */
const linkedGroups = computed(() => currentGame.groups.filter(group => draft.working.groups.includes(group.id)))

const getModGroups = computed(() => {
  const map = new Map<string, { id: string, name: string }[]>()
  for (const group of linkedGroups.value) {
    for (const name of group.mods) {
      const list = map.get(name) ?? []
      list.push({ id: group.id, name: group.name })
      map.set(name, list)
    }
  }
  return map
})

const statusOptions = computed(() => {
  const total = draft.totalCount
  return [
    {
      value: 'all',
      label: t('mods.status.all'),
      count: total,
    },
    {
      value: 'on',
      label: t('mods.status.on'),
      count: draft.enabledCount,
    },
    {
      value: 'off',
      label: t('mods.status.off'),
      count: total - draft.enabledCount,
    },
    {
      value: 'issues',
      label: t('mods.status.issues'),
      count: draft.issueCount,
    },
  ]
})

const groupOptions = computed(() => {
  const mods = draft.working.mods
  const query = groupQuery.value.trim().toLowerCase()
  return [
    ...linkedGroups.value.map(group => ({
      id: group.id,
      label: group.name,
      count: mods.filter(mod => group.mods.includes(mod.name)).length,
    })),
    {
      id: 'none',
      label: t('mods.filters.noGroup'),
      count: mods.filter(mod => !getModGroups.value.has(mod.name)).length,
    },
  ].filter(option => !query || option.label.toLowerCase().includes(query))
})

const groupLabel = computed(() => {
  const ids = filters.value.groups
  if (!ids.length)
    return t('mods.filters.any')
  if (ids.length > 1)
    return t('mods.filters.groupCount', ids.length)
  return ids[0] === 'none'
    ? t('mods.filters.noGroup')
    : currentGame.groups.find(g => g.id === ids[0])?.name ?? t('mods.filters.groupCount', 1)
})

const hasDateFilter = computed(() => !!(filters.value.dateFrom || filters.value.dateTo))

const dateLabel = computed(() => {
  if (!hasDateFilter.value)
    return t('mods.filters.any')
  const short = (value: string) => value
    ? new Date(`${value}T12:00:00`).toLocaleDateString('en-GB', { day: '2-digit', month: 'short' })
    : '…'
  return `${short(filters.value.dateFrom)}–${short(filters.value.dateTo)}`
})

const rows = computed(() => {
  const f = filters.value
  const query = f.query.trim().toLowerCase()
  const position = f.position.trim()

  return draft.working.mods.filter((mod) => {
    if (f.status === 'on' && !mod.enabled)
      return false
    if (f.status === 'off' && mod.enabled)
      return false
    if (f.status === 'issues' && !draft.errors.has(mod.name))
      return false
    if (f.source !== 'all' && display.source(mod) !== f.source)
      return false
    if (position && !String((draft.positions.get(mod.name) ?? 0) + 1).startsWith(position))
      return false
    if (f.dateFrom || f.dateTo) {
      const day = toDay(mod.lastUpdated)
      if (!day || (f.dateFrom && day < f.dateFrom) || (f.dateTo && day > f.dateTo))
        return false
    }
    if (f.groups.length) {
      const ids = (getModGroups.value.get(mod.name) ?? []).map(g => g.id)
      const hit = f.groups.some(id => id === 'none'
        ? ids.length === 0
        : ids.includes(id))
      if (!hit)
        return false
    }
    if (!query)
      return true
    const haystacks = [
      mod.name.toLowerCase(),
      (display.customName(mod.name, mod) ?? '').toLowerCase(),
    ]
    return haystacks.some(h => h.includes(query) || h.includes(query.replace(SPACE_PATTERN, '_')))
  })
})

const hasFilters = computed(() => {
  const f = filters.value
  return f.status !== 'all' || !!f.position.trim() || !!f.query.trim() || f.source !== 'all' || hasDateFilter.value || f.groups.length > 0
})

const canReorder = computed(() => {
  const [sort] = sorting.value
  return !draft.isAuto && sort?.id === 'load' && !sort.desc && !hasFilters.value
})

// Functions
function getRowId(mod: Mod) {
  return mod.name
}

function clearFilters() {
  filters.value = {
    status: 'all',
    position: '',
    query: '',
    source: 'all',
    dateFrom: '',
    dateTo: '',
    groups: [],
  }
}

function setLastDays(days: number) {
  const today = new Date()
  const from = new Date(today.getTime() - days * 86_400_000)
  filters.value.dateFrom = toDay(from.toISOString())!
  filters.value.dateTo = toDay(today.toISOString())!
}

/** `YYYY-MM-DD` in local time. */
function toDay(value: Nullable<string>) {
  if (!value)
    return null
  const date = new Date(value)
  if (Number.isNaN(date.getTime()))
    return null
  const pad = (n: number) => String(n).padStart(2, '0')
  return `${date.getFullYear()}-${pad(date.getMonth() + 1)}-${pad(date.getDate())}`
}

// Column comparators (ascending; TanStack reverses for desc)
type ModSortFn = SortFn<AppTableFeatures, Mod>

const sortByName: ModSortFn = (a, b) => display.showFileNames.value
  ? compareModNames(a.original.name, b.original.name)
  : display.title(a.original.name, a.original).localeCompare(display.title(b.original.name, b.original))

const sortByUpdated: ModSortFn = (a, b) =>
  (toDay(a.original.lastUpdated) ?? '').localeCompare(toDay(b.original.lastUpdated) ?? '')

// Drag and drop (Custom order only, with every row visible in load order)
function onDragStart() {
  document.body.classList.add('is-dragging')
}

function onDragEnd(event: DragEndEvent) {
  document.body.classList.remove('is-dragging')

  const { source } = event.operation
  if (event.canceled || !isSortable(source) || source.initialIndex === source.index || !canReorder.value)
    return

  const names = draft.loadList.map(mod => mod.name)
  draft.setOrder(arrayMove(names, source.initialIndex, source.index))
}

defineExpose({ canReorder })
</script>

<style>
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
