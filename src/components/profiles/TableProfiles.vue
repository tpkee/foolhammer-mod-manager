<template>
  <div class="contents">
    <app-table
      v-model:sorting="sorting"
      v-model:global-filter="query"
      :data="rows"
      :loading="isLoading && !rows.length"
      :get-row-id="row => row.id"
    >
      <app-table-column id="search" hidden searchable>
        <template #default="{ row }: { row: ProfileRow }">
          {{ row.name }}
        </template>
      </app-table-column>

      <app-table-column id="name" :header="$t('profiles.columns.name')" :sort-fn="sortByName" sortable :span="5">
        <template #default="{ row }: { row: ProfileRow }">
          <button
            type="button"
            class="max-w-full flex items-center gap-2 py-1 text-left"
            :title="row.isCurrent ? $t('profiles.editMods') : $t('profiles.makeActiveAndEdit')"
          >
            <span class="font-medium truncate">{{ row.name }}</span>
            <span v-if="row.isCurrent" class="shrink-0 text-[11px] font-semibold text-ok-fg px-2 py-px border border-ok-line rounded-full">{{ $t('profiles.active') }}</span>
            <span v-if="row.isDefault" class="shrink-0 text-[11px] text-accent-soft bg-accent-bg px-2 py-px rounded-full">{{ $t('profiles.default') }}</span>
          </button>
        </template>
      </app-table-column>

      <app-table-column id="mods" :header="$t('profiles.columns.mods')" :sort-fn="sortByEnabled" sortable :span="2" cell-class="text-[13px] text-fg-2 tabular-nums">
        <template #default="{ row }: { row: ProfileRow }">
          {{ row.enabled }} / {{ row.total }}
        </template>
      </app-table-column>

      <app-table-column id="order" :header="$t('profiles.columns.order')" :span="2" cell-class="text-[13px] text-muted">
        <template #default="{ row }: { row: ProfileRow }">
          {{ row.isAuto ? $t('profiles.order.auto') : $t('profiles.order.custom') }}
        </template>
      </app-table-column>

      <app-table-column id="groups" :header="$t('profiles.columns.groups')" :sort-fn="sortByGroups" sortable :span="4" cell-class="text-[13px] text-muted">
        <template #default="{ row }: { row: ProfileRow }">
          <span class="block truncate">{{ row.groups.length ? row.groups.join(', ') : '—' }}</span>
        </template>
      </app-table-column>

      <app-table-column id="actions" width="49px" cell-class="text-right" />

      <template #filters>
        <th class="py-1.5 px-[5px] pl-3.5 font-normal">
          <label class="flex items-center gap-1.5 px-2 border border-field rounded-[7px] bg-bg focus-within:border-accent">
            <svg aria-hidden="true" width="13" height="13" viewBox="0 0 24 24" fill="none" stroke="#8A93A1" stroke-width="2" stroke-linecap="round"><circle cx="11" cy="11" r="7" /><path d="m20 20-3.5-3.5" /></svg>
            <span class="sr-only">{{ $t('profiles.filterLabel') }}</span>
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
        <th v-for="i in 4" :key="i" class="px-[5px] last:pr-3.5" />
      </template>

      <template #row="{ row }">
        <!-- Whole row opens the profile; the name button bubbles here for keyboard users -->
        <app-table-row :row="row" class="cursor-pointer" :class="{ 'bg-[#14121F]': row.original.isCurrent }" @click="openMods(row.original.id)">
          <template #actions>
            <div class="inline-flex" @click.stop>
              <app-options :label="$t('common.actionsFor', { name: row.original.name })" :options="menuFor(row.original)" align="end" />
            </div>
          </template>
        </app-table-row>
      </template>

      <template #empty>
        <template v-if="currentGame.fetchStatus === 'error'">
          <p class="m-0 mb-3">
            {{ $t('profiles.empty.loadError') }}
          </p>
          <app-button variant="secondary" size="sm" @click="retry">
            {{ $t('common.tryAgain') }}
          </app-button>
        </template>
        <template v-else-if="currentGame.profiles.length">
          {{ $t('profiles.empty.noMatch') }}
        </template>
        <template v-else>
          <p class="m-0 mb-1.5 text-fg font-semibold">
            {{ $t('profiles.empty.title') }}
          </p>
          <p class="m-0">
            {{ $t('profiles.empty.text') }}
          </p>
          <app-button variant="secondary" size="sm" class="mt-3" @click="emit('create')">
            {{ $t('profiles.new') }}
          </app-button>
        </template>
      </template>
    </app-table>

    <dialog-rename-profile v-model:open="renaming" :profile-id="targetId" />
    <dialog-merge-profile v-model:open="merging" />
    <dialog-delete-profile v-model:open="deleting" :profile-id="targetId" />
    <dialog-export v-model:open="exporting" :target="targetId ? { type: 'profile', id: targetId } : null" />
    <dialog-switch-profile v-model:target="pendingSwitch" />
  </div>
</template>

<script setup lang="ts">
import type { SortFn, SortingState } from '@tanstack/vue-table'
import type { AppOption } from '~/components/app/AppOptions.vue'
import type { AppTableFeatures } from '~/utils/table'

interface ProfileRow {
  id: string
  name: string
  isCurrent: boolean
  isDefault: boolean
  enabled: number
  total: number
  isAuto: boolean
  groups: string[]
}

const emit = defineEmits<{
  create: []
}>()

const { t } = useI18n()
const currentGame = useCurrentGameStore()
const draft = useDraftStore()
const { pendingSwitch, switchTo, activate, duplicate, setDefault } = useProfileActions()

// Dialogs; rename, export and delete act on `targetId`
const targetId = ref('')
const renaming = ref(false)
const merging = ref(false)
const deleting = ref(false)
const exporting = ref(false)

const { toast } = useToastStore()

const isLoading = computed(() => currentGame.fetchStatus === 'pending')

function retry() {
  currentGame.retry().catch(() => toast(t('toasts.gameLoadError')))
}

async function attempt(action: () => Promise<void>, failure: string) {
  try {
    await action()
  }
  catch (error) {
    console.error(failure, error)
    toast(failure)
  }
}

const sorting = ref<SortingState>([
  { id: 'name', desc: false },
])
const query = ref('')

const onlyOne = computed(() => currentGame.profiles.length < 2)

/** The active profile shows its unsaved edits. */
const rows = computed<ProfileRow[]>(() => currentGame.profiles.map((profile) => {
  const isCurrent = profile.id === currentGame.profileId
  const groupIds = isCurrent
    ? draft.working.groups
    : profile.groups
  return {
    id: profile.id,
    name: profile.name,
    isCurrent,
    isDefault: profile.id === currentGame.game?.defaultProfile,
    enabled: isCurrent
      ? draft.working.mods.filter(m => m.enabled).length
      : profile.enabledCount,
    total: isCurrent
      ? draft.working.mods.length
      : profile.mods.length,
    isAuto: isCurrent
      ? draft.isAuto
      : !profile.manualMode,
    groups: groupIds
      .map(id => currentGame.groups.find(g => g.id === id)?.name)
      .filter((name): name is string => !!name),
  }
}))

// Column comparators (ascending; TanStack reverses for desc)
type ProfileSortFn = SortFn<AppTableFeatures, ProfileRow>
const sortByName: ProfileSortFn = (a, b) => a.original.name.localeCompare(b.original.name)
const sortByEnabled: ProfileSortFn = (a, b) => a.original.enabled - b.original.enabled
const sortByGroups: ProfileSortFn = (a, b) => a.original.groups.length - b.original.groups.length

function openMods(profileId: string) {
  activate(profileId, () => navigateTo('/'))
}

function menuFor(row: ProfileRow): AppOption[] {
  return [
    {
      label: row.isCurrent
        ? t('profiles.editMods')
        : t('profiles.menu.makeActive'),
      callback: () => row.isCurrent
        ? void navigateTo('/')
        : switchTo(row.id),
    },
    {
      label: t('common.renameEllipsis'),
      callback: () => {
        targetId.value = row.id
        renaming.value = true
      },
    },
    {
      label: t('profiles.menu.duplicate'),
      // Async callbacks keep the menu open with a spinner until they finish
      callback: () => attempt(() => duplicate(row.id), t('profiles.errors.duplicate')),
    },
    {
      label: t('profiles.menu.export'),
      callback: () => {
        targetId.value = row.id
        exporting.value = true
      },
    },
    {
      label: t('profiles.menu.copyFrom'),
      disabled: onlyOne.value,
      // Copies into the active profile's draft, so make this one active first
      callback: () => activate(row.id, () => merging.value = true),
    },
    ...(row.isDefault
      ? []
      : [
          {
            label: t('profiles.menu.setDefault'),
            callback: () => attempt(() => setDefault(row.id), t('profiles.errors.setDefault')),
          },
        ]),
    { separator: true, label: '' },
    {
      label: t('common.deleteEllipsis'),
      danger: true,
      disabled: onlyOne.value,
      callback: () => {
        targetId.value = row.id
        deleting.value = true
      },
    },
  ]
}
</script>
