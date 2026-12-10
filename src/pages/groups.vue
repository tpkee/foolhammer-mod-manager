<template>
  <div>
    <!-- Group detail, while the game is still loading -->
    <div v-if="requestedId && !selected && isLoading" class="p-6 flex items-center gap-2.5 text-muted" role="status">
      <app-spinner class="size-4 animate-spin" />
      {{ $t('groups.loading') }}
    </div>

    <!-- Group detail -->
    <div v-else-if="selected" class="p-6 flex flex-col gap-[18px]">
      <button
        type="button"
        class="self-start flex items-center gap-1.5 py-[5px] pr-2.5 pl-1.5 -ml-1.5 rounded-lg text-[13px] text-muted hover:bg-hover"
        @click="navigateTo('/groups')"
      >
        <svg aria-hidden="true" width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="m15 18-6-6 6-6" /></svg>
        {{ $t('groups.title') }}
      </button>

      <div class="flex flex-wrap items-center gap-2.5">
        <h1 class="m-0 flex-1 text-[22px] font-semibold tracking-[-0.01em] break-words">
          {{ selected.name }}
        </h1>
        <app-button variant="secondary" @click="targetId = selected.id; renaming = true">
          {{ $t('common.rename') }}
        </app-button>
        <app-button variant="danger" @click="targetId = selected.id; deleting = true">
          {{ $t('common.delete') }}
        </app-button>
      </div>

      <div class="flex flex-wrap gap-[18px] items-start">
        <section class="flex-[3_1_420px] min-w-0 flex flex-col gap-2.5">
          <div class="flex items-center gap-2.5">
            <h2 class="m-0 flex-1 text-base font-semibold">
              {{ $t('mods.title') }} <span class="text-muted-2 font-normal">{{ selected.mods.length }}</span>
            </h2>
            <app-button variant="secondary" size="sm" @click="targetId = selected.id; addingMods = true">
              <svg aria-hidden="true" width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.2" stroke-linecap="round"><path d="M12 5v14M5 12h14" /></svg>
              {{ $t('mods.addMods') }}
            </app-button>
          </div>

          <app-table v-model:sorting="modSorting" :data="groupMods" :get-row-id="row => row.name" class="[&_table]:min-w-0">
            <app-table-column id="name" :header="$t('groups.columns.name')" :sort-fn="sortByTitle" sortable>
              <template #default="{ row }: { row: GroupModRow }">
                <span class="flex items-center gap-2 min-w-0">
                  <span class="font-medium truncate">{{ row.title }}</span>
                </span>
                <span class="block text-xs text-faint font-mono truncate">{{ row.name }}</span>
              </template>
            </app-table-column>

            <app-table-column id="source" :header="$t('groups.columns.source')" width="90px" cell-class="text-xs text-muted">
              <template #default="{ row }: { row: GroupModRow }">
                {{ row.source }}
              </template>
            </app-table-column>

            <app-table-column id="remove" width="49px" cell-class="text-right">
              <template #default="{ row }: { row: GroupModRow }">
                <button
                  type="button"
                  class="size-[30px] inline-grid place-items-center rounded-[7px] text-muted-2 hover:bg-hover"
                  :title="$t('groups.removeMod')"
                  :aria-label="$t('groups.removeModNamed', { name: row.title })"
                  :disabled="isBusy"
                  @click="removeMod(row.name)"
                >
                  <svg aria-hidden="true" width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.4" stroke-linecap="round"><path d="M6 6l12 12M18 6 6 18" /></svg>
                </button>
              </template>
            </app-table-column>

            <template #empty>
              <p class="m-0 mb-3">
                {{ $t('groups.noMods') }}
              </p>
              <app-button variant="secondary" size="sm" @click="targetId = selected.id; addingMods = true">
                {{ $t('mods.addMods') }}
              </app-button>
            </template>
          </app-table>
        </section>

        <section class="flex-[2_1_260px] min-w-0 flex flex-col gap-2.5">
          <h2 class="m-0 text-base font-semibold">
            {{ $t('groups.linkedProfiles') }}
          </h2>
          <p class="m-0 text-[13px] text-muted-2">
            {{ $t('groups.linkedProfilesHint') }}
          </p>
          <p v-if="!linkedProfiles.length" class="m-0 px-3 py-6 border border-line rounded-[10px] text-center text-[13px] text-muted">
            {{ $t('groups.noProfiles') }}
          </p>
          <app-checkbox
            v-for="profile in linkedProfiles"
            :key="profile.id"
            :model-value="profile.on"
            :disabled="isBusy"
            class="px-3 py-2.5 border border-line rounded-[10px]"
            @update:model-value="setLinked(profile.id, !profile.on)"
          >
            <template #label>
              <span class="flex-1">
                <span class="block font-medium">{{ profile.name }}</span>
                <span class="block text-xs text-muted-2">{{ profile.meta }}</span>
              </span>
            </template>
          </app-checkbox>
        </section>
      </div>
    </div>

    <!-- Group list -->
    <div v-else class="p-6 flex flex-col gap-4">
      <div class="flex flex-wrap items-end justify-between gap-4">
        <div>
          <h1 class="m-0 text-[22px] font-semibold tracking-[-0.01em]">
            {{ $t('groups.title') }}
          </h1>
          <p class="mt-1 text-muted max-w-[620px]">
            {{ $t('groups.subtitle') }}
          </p>
        </div>
        <app-button :disabled="!gameStore.selectedGame" @click="creating = true">
          <svg aria-hidden="true" width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.2" stroke-linecap="round"><path d="M12 5v14M5 12h14" /></svg>
          {{ $t('groups.new') }}
        </app-button>
      </div>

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
          <table-row :row="row" class="cursor-pointer" @click="openGroup(row.original.id)" />
        </template>

        <template #filters>
          <th class="py-1.5 px-[5px] pl-3.5 font-normal">
            <label class="flex items-center gap-1.5 px-2 border border-field rounded-[7px] bg-bg focus-within:border-accent">
              <svg aria-hidden="true" width="13" height="13" viewBox="0 0 24 24" fill="none" stroke="#8A93A1" stroke-width="2" stroke-linecap="round"><circle cx="11" cy="11" r="7" /><path d="m20 20-3.5-3.5" /></svg>
              <span class="sr-only">{{ $t('groups.filterLabel') }}</span>
              <input
                v-model="query"
                type="search"
                :placeholder="$t('common.filterByName')"
                class="flex-1 min-w-0 bg-transparent border-0 py-[5px] text-xs text-fg outline-none placeholder:text-faint"
              >
            </label>
          </th>
          <th v-for="i in 3" :key="i" class="px-[5px] last:pr-3.5" />
        </template>

        <template #empty>
          <template v-if="!gameStore.selectedGame">
            {{ $t('groups.empty.noGame') }}
          </template>
          <template v-else-if="gameStore.fetchStatus === 'error'">
            <p class="m-0 mb-3">
              {{ $t('groups.empty.loadError') }}
            </p>
            <app-button variant="secondary" size="sm" @click="retry">
              {{ $t('common.tryAgain') }}
            </app-button>
          </template>
          <template v-else>
            <p class="m-0 mb-3">
              {{ gameStore.getGroups.length ? $t('groups.empty.noMatch') : $t('groups.empty.title') }}
            </p>
            <app-button v-if="!gameStore.getGroups.length" variant="secondary" size="sm" @click="creating = true">
              {{ $t('groups.new') }}
            </app-button>
          </template>
        </template>
      </app-table>
    </div>

    <dialog-new-group v-model:open="creating" />
    <dialog-rename-group v-model:open="renaming" :group-id="targetId" />
    <dialog-delete-group v-model:open="deleting" :group-id="targetId" />
    <dialog-add-mods v-model:open="addingMods" :group-id="targetId" />
  </div>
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

interface GroupModRow {
  name: string
  title: string
  source: string
}

const { t } = useI18n()
const gameStore = useGameStore()
const display = useModDisplay()
const { toast } = useToast()
const route = useRoute()

// Dialogs; all but "new" act on `targetId`
const targetId = ref('')
const creating = ref(false)
const renaming = ref(false)
const deleting = ref(false)
const addingMods = ref(false)

function openDialog(groupId: string, dialog: Ref<boolean>) {
  targetId.value = groupId
  dialog.value = true
}

const isLoading = computed(() => !!gameStore.selectedGame && gameStore.fetchStatus === 'pending')

function retry() {
  gameStore.fetchGame().catch(() => toast(t('toasts.gameLoadError')))
}

// List
const sorting = ref<SortingState>([
  { id: 'name', desc: false },
])
const query = ref('')

const rows = computed<GroupRow[]>(() => gameStore.getGroups.map(group => ({
  id: group.id,
  name: group.name,
  mods: group.mods.length,
  profiles: gameStore.getProfiles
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
      callback: () => openDialog(row.id, renaming),
    },
    {
      label: t('groups.menu.addMods'),
      callback: () => openDialog(row.id, addingMods),
    },
    { separator: true, label: '' },
    {
      label: t('common.deleteEllipsis'),
      danger: true,
      callback: () => openDialog(row.id, deleting),
    },
  ]
}

// Detail (`?group=<id>`; an unknown id falls back to the list)
const requestedId = computed(() => typeof route.query.group === 'string'
  ? route.query.group
  : null)
const selected = computed(() => gameStore.getGroups.find(g => g.id === requestedId.value) ?? null)

// Edits apply right away; `isBusy` blocks new ones until the game is refetched
const isBusy = ref(false)

async function applyEdit(command: string, args: Record<string, unknown>, failure: string) {
  const gameId = gameStore.selectedGame
  const groupId = selected.value?.id
  if (!gameId || !groupId || isBusy.value)
    return
  isBusy.value = true
  try {
    await useTauriInvoke(command, { gameId, groupId, ...args })
    await gameStore.fetchGame()
  }
  catch (error) {
    console.error(failure, error)
    toast(failure)
  }
  finally {
    isBusy.value = false
  }
}

function removeMod(name: string) {
  const mods = selected.value?.mods.filter(m => m !== name) ?? []
  return applyEdit('set_group_mods', { mods }, t('groups.errors.removeMod'))
}

/** Linking adds the group's mods to the profile; unlinking removes the ones only there because of it. */
function setLinked(profileId: string, on: boolean) {
  return on
    ? applyEdit('add_group_profile', { profileId }, t('groups.errors.link'))
    : applyEdit('remove_group_profile', { profileId }, t('groups.errors.unlink'))
}

const modSorting = ref<SortingState>([
  { id: 'name', desc: false },
])

const groupMods = computed<GroupModRow[]>(() => (selected.value?.mods ?? []).map((name) => {
  const pack = gameStore.getGameMods.find(p => p.name === name)
  return {
    name,
    title: display.title(name),
    source: pack
      ? display.sourceLabel(pack)
      : '',
  }
}))

const sortByTitle: SortFn<AppTableFeatures, GroupModRow> = (a, b) => a.original.title.localeCompare(b.original.title)

const linkedProfiles = computed(() => {
  const group = selected.value
  if (!group)
    return []
  return gameStore.getProfiles.map((profile) => {
    const on = profile.groups.includes(group.id)
    const adds = group.mods.filter(name => !profile.mods.some(m => m.name === name)).length
    return {
      id: profile.id,
      name: profile.name,
      on,
      meta: on
        ? t('groups.profileMeta.linked')
        : adds
          ? t('groups.profileMeta.adds', adds)
          : t('groups.profileMeta.hasAll'),
    }
  })
})
</script>
