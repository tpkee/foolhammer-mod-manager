<template>
  <app-table
    v-model:sorting="sorting"
    v-model:global-filter="query"
    :data="rows"
    :loading="isLoading && !rows.length"
    :get-row-id="row => row.id"
  >
    <app-table-column id="search" hidden searchable>
      <template #default="{ row }: { row: GroupRow }">
        {{ row.name }}
      </template>
    </app-table-column>

    <app-table-column id="name" :header="$t('groups.columns.name')" :sort-fn="sortByName" sortable :span="5">
      <template #default="{ row }: { row: GroupRow }">
        <button type="button" class="max-w-full py-1 text-left font-medium truncate">
          {{ row.name }}
        </button>
      </template>
    </app-table-column>

    <app-table-column id="mods" :header="$t('groups.columns.mods')" :sort-fn="sortByMods" sortable :span="2" cell-class="text-[13px] text-fg-2">
      <template #default="{ row }: { row: GroupRow }">
        {{ $t('mods.modCount', row.mods) }}
      </template>
    </app-table-column>

    <app-table-column id="profiles" :header="$t('groups.linkedProfiles')" :sort-fn="sortByProfiles" sortable :span="4" cell-class="text-[13px] text-muted">
      <template #default="{ row }: { row: GroupRow }">
        <span class="block truncate">{{ row.profiles.length ? row.profiles.join(', ') : '—' }}</span>
      </template>
    </app-table-column>

    <app-table-column id="actions" width="49px" cell-class="text-right">
      <template #default="{ row }: { row: GroupRow }">
        <div class="inline-flex" @click.stop>
          <app-options :label="$t('common.actionsFor', { name: row.name })" :options="menuFor(row)" align="end" />
        </div>
      </template>
    </app-table-column>

    <!-- Whole row opens the group; the name button bubbles here for keyboard users -->
    <template #row="{ row }">
      <app-table-row :row="row" class="cursor-pointer" @click="openGroup(row.original.id)" />
    </template>

    <template #filters>
      <th class="py-1.5 px-[5px] pl-3.5 font-normal">
        <label class="flex items-center gap-1.5 px-2 border border-field rounded-[7px] bg-bg focus-within:border-accent">
          <svg aria-hidden="true" width="13" height="13" viewBox="0 0 24 24" fill="none" stroke="#8A93A1" stroke-width="2" stroke-linecap="round"><circle cx="11" cy="11" r="7" /><path d="m20 20-3.5-3.5" /></svg>
          <span class="sr-only">{{ $t('groups.filterLabel') }}</span>
          <input
            v-model="query"
            autocorrect="off"
            autocapitalize="off"
            spellcheck="false"
            type="search"
            :placeholder="$t('common.filterByName')"
            class="flex-1 min-w-0 bg-transparent border-0 py-[5px] text-xs text-fg outline-none placeholder:text-faint"
          >
        </label>
      </th>
      <th v-for="i in 3" :key="i" class="px-[5px] last:pr-3.5" />
    </template>

    <template #empty>
      <template v-if="currentGame.fetchStatus === 'error'">
        <p class="m-0 mb-3">
          {{ $t('groups.empty.loadError') }}
        </p>
        <app-button variant="secondary" size="sm" @click="retry">
          {{ $t('common.tryAgain') }}
        </app-button>
      </template>
      <template v-else>
        <p class="m-0 mb-3">
          {{ currentGame.groups.length ? $t('groups.empty.noMatch') : $t('groups.empty.title') }}
        </p>
        <app-button v-if="!currentGame.groups.length" variant="secondary" size="sm" @click="emit('create')">
          {{ $t('groups.new') }}
        </app-button>
      </template>
    </template>
  </app-table>
</template>

<script setup lang="ts">
import type { SortFn, SortingState } from '@tanstack/vue-table'
import type { AppOption } from '~/components/app/AppOptions.vue'
import type { AppTableFeatures } from '~/utils/table'

interface GroupRow {
  id: string
  name: string
  mods: number
  profiles: string[]
}

const emit = defineEmits<{
  create: []
  rename: [groupId: string]
  addMods: [groupId: string]
  export: [groupId: string]
  delete: [groupId: string]
}>()

const { t } = useI18n()
const currentGame = useCurrentGameStore()
const { toast } = useToastStore()

const isLoading = computed(() => currentGame.fetchStatus === 'pending')

function retry() {
  currentGame.retry().catch(() => toast(t('toasts.gameLoadError')))
}

// List
const sorting = ref<SortingState>([
  { id: 'name', desc: false },
])
const query = ref('')

const rows = computed<GroupRow[]>(() => currentGame.groups.map(group => ({
  id: group.id,
  name: group.name,
  mods: group.mods.length,
  profiles: currentGame.profiles
    .filter(p => p.groups.includes(group.id))
    .map(p => p.name),
})))

type GroupSortFn = SortFn<AppTableFeatures, GroupRow>
const sortByName: GroupSortFn = (a, b) => a.original.name.localeCompare(b.original.name)
const sortByMods: GroupSortFn = (a, b) => a.original.mods - b.original.mods
const sortByProfiles: GroupSortFn = (a, b) => a.original.profiles.length - b.original.profiles.length

function openGroup(groupId: string) {
  navigateTo({
    path: '/groups',
    query: { group: groupId },
  })
}

function menuFor(row: GroupRow): AppOption[] {
  return [
    {
      label: t('groups.menu.open'),
      callback: () => openGroup(row.id),
    },
    {
      label: t('common.renameEllipsis'),
      callback: () => emit('rename', row.id),
    },
    {
      label: t('groups.menu.addMods'),
      callback: () => emit('addMods', row.id),
    },
    {
      label: t('groups.menu.export'),
      callback: () => emit('export', row.id),
    },
    { separator: true, label: '' },
    {
      label: t('common.deleteEllipsis'),
      danger: true,
      callback: () => emit('delete', row.id),
    },
  ]
}
</script>
