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
        <app-button variant="secondary" @click="targetId = selected.id; exporting = true">
          {{ $t('common.export') }}
        </app-button>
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
        <div class="flex gap-2">
          <app-button variant="secondary" class="font-medium" @click="importing = true">
            <svg aria-hidden="true" width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M12 3v12M7 10l5 5 5-5" /><path d="M4 17v2a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2v-2" /></svg>
            {{ $t('common.import') }}
          </app-button>
          <app-button @click="creating = true">
            <svg aria-hidden="true" width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.2" stroke-linecap="round"><path d="M12 5v14M5 12h14" /></svg>
            {{ $t('groups.new') }}
          </app-button>
        </div>
      </div>

      <table-groups
        @create="creating = true"
        @rename="id => openDialog(id, 'renaming')"
        @add-mods="id => openDialog(id, 'addingMods')"
        @export="id => openDialog(id, 'exporting')"
        @delete="id => openDialog(id, 'deleting')"
      />
    </div>

    <dialog-new-group v-model:open="creating" />
    <dialog-import v-model:open="importing" />
    <dialog-export v-model:open="exporting" :target="targetId ? { type: 'group', id: targetId } : null" />
    <dialog-rename-group v-model:open="renaming" :group-id="targetId" />
    <dialog-delete-group v-model:open="deleting" :group-id="targetId" />
    <dialog-add-mods v-model:open="addingMods" :group-id="targetId" />
    <dialog-unlink-group
      v-model:open="unlinking.open"
      :group-name="selected?.name ?? ''"
      :profile-name="unlinking.profile?.name ?? ''"
      :loading="isBusy"
      @confirm="confirmUnlink"
    />
  </div>
</template>

<script setup lang="ts">
import type { SortFn, SortingState } from '@tanstack/vue-table'
import type { AppTableFeatures } from '~/utils/table'

interface GroupModRow {
  name: string
  title: string
  source: string
}

const { t } = useI18n()
const currentGame = useCurrentGameStore()
const display = useModDisplay()
const { toast } = useToastStore()
const route = useRoute()

// Dialogs; all but "new" act on `targetId`
const targetId = ref('')
const creating = ref(false)
const renaming = ref(false)
const deleting = ref(false)
const addingMods = ref(false)
const exporting = ref(false)
const importing = ref(false)

const dialogs = {
  renaming,
  deleting,
  addingMods,
  exporting,
}

function openDialog(groupId: string, dialog: keyof typeof dialogs) {
  targetId.value = groupId
  dialogs[dialog].value = true
}

const isLoading = computed(() => currentGame.fetchStatus === 'pending')

// Detail (`?group=<id>`; an unknown id falls back to the list)
const requestedId = computed(() => typeof route.query.group === 'string'
  ? route.query.group
  : null)
const selected = computed(() => currentGame.groups.find(g => g.id === requestedId.value) ?? null)

const { mutateAsync: setGroupMods } = useSetGroupMods()
const { mutateAsync: addGroupProfile } = useAddGroupProfile()
const { mutateAsync: removeGroupProfile } = useRemoveGroupProfile()

// Edits apply right away; `isBusy` blocks new ones until the game is refetched
const isBusy = ref(false)

async function applyEdit(edit: (ids: { gameId: string, groupId: string }) => Promise<unknown>, failure: string) {
  const gameId = currentGame.gameId
  const groupId = selected.value?.id
  if (!groupId || isBusy.value)
    return
  isBusy.value = true
  try {
    await edit({ gameId, groupId })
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
  return applyEdit(ids => setGroupMods({ ...ids, mods }), t('groups.errors.removeMod'))
}

const unlinking = reactive({
  open: false,
  profile: null as Nullable<{ id: string, name: string }>,
})

/**
 * Linking adds the group's mods to the profile. Unlinking asks first whether the mods only
 * there because of the group leave with it or stay as the profile's own.
 */
function setLinked(profileId: string, on: boolean) {
  if (on)
    return applyEdit(ids => addGroupProfile({ ...ids, profileId }), t('groups.errors.link'))
  if (!selected.value?.mods.length)
    return unlinkProfile(profileId, false)
  unlinking.profile = currentGame.profiles.find(p => p.id === profileId) ?? null
  unlinking.open = true
}

function unlinkProfile(profileId: string, keepMods: boolean) {
  return applyEdit(ids => removeGroupProfile({ ...ids, profileId, keepMods }), t('groups.errors.unlink'))
}

async function confirmUnlink(keepMods: boolean) {
  if (unlinking.profile)
    await unlinkProfile(unlinking.profile.id, keepMods)
  unlinking.open = false
}

const modSorting = ref<SortingState>([
  { id: 'name', desc: false },
])

const groupMods = computed<GroupModRow[]>(() => (selected.value?.mods ?? []).map((name) => {
  const pack = currentGame.packs.find(p => p.name === name)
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
  return currentGame.profiles.map((profile) => {
    const on = profile.groups.includes(group.id)
    const adds = group.mods.filter(name => !profile.mods.includes(name)).length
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
