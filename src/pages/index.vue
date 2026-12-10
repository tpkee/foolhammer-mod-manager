<template>
  <div class="p-6 flex flex-col flex-1">
    <template v-if="gameStore.getProfile">
      <div class="flex flex-wrap items-end justify-between gap-4">
        <div>
          <h1 class="m-0 text-[22px] font-semibold tracking-[-0.01em]">
            {{ $t('mods.title') }}
          </h1>
          <p class="mt-1 text-muted">
            <i18n-t keypath="mods.subtitle" scope="global">
              <template #profile>
                <strong class="text-fg font-semibold">{{ gameStore.getProfile.name }}</strong>
              </template>
            </i18n-t>
          </p>
        </div>
        <app-button variant="secondary" class="font-medium" @click="addingMods = true">
          <svg aria-hidden="true" width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.2" stroke-linecap="round"><path d="M12 5v14M5 12h14" /></svg>
          {{ $t('mods.addMods') }}
        </app-button>
      </div>

      <!-- Linked groups -->
      <div data-tour="groups" class="flex flex-wrap items-center gap-2 mt-3.5 p-1.5 rounded-[10px]">
        <span class="text-xs text-muted-2 mr-1">{{ $t('mods.linkedGroups') }}</span>
        <span
          v-for="group in linkedShown"
          :key="group.id"
          class="inline-flex items-center gap-1.5 py-[3px] pr-1 pl-2.5 border border-line-3 rounded-full text-[13px] bg-chip"
        >
          <IconMiLayers class="size-3.5 text-accent-fg" />
          {{ group.name }} <span class="text-muted-2 text-xs">{{ $t('mods.modCount', group.mods.length) }}</span>
          <button
            type="button"
            class="size-[22px] rounded-full grid place-items-center text-muted-2 hover:bg-hover"
            :aria-label="$t('mods.unlinkGroup', { name: group.name })"
            @click="draft.unlinkGroup(group.id)"
          >
            <IconMiClose class="size-3" />
          </button>
        </span>
        <button
          v-if="linked.length > 4"
          type="button"
          class="px-3 py-1 border border-line-3 rounded-full text-[13px] text-accent-pale hover:bg-hover"
          :aria-expanded="showAllLinked"
          @click="showAllLinked = !showAllLinked"
        >
          {{ showAllLinked ? $t('common.showLess') : $t('common.more', { count: linked.length - 3 }) }}
        </button>
        <span v-if="!linked.length" class="text-[13px] text-faint">{{ $t('mods.noLinkedGroups') }}</span>
        <button
          type="button"
          class="px-3 py-1 border border-dashed border-line-dashed rounded-full text-[13px] text-fg-2 hover:bg-hover"
          @click="linking = true"
        >
          {{ $t('mods.linkGroup') }}
        </button>
      </div>

      <!-- Controls -->
      <div class="flex flex-wrap items-center gap-2.5 mt-3">
        <button
          v-if="table?.hasFilters"
          type="button"
          class="px-3 py-[7px] border border-field rounded-full text-[13px] text-fg-2 hover:bg-hover"
          @click="table?.clearFilters()"
        >
          {{ $t('mods.columnFilters', filterCount) }} · {{ $t('common.clear') }}
        </button>
        <app-switch
          data-tour="order"
          :model-value="!draft.isAuto"
          :title="orderHint"
          class="ml-auto"
          @update:model-value="draft.setMode($event)"
        >
          {{ $t('mods.customLoadOrder') }}
        </app-switch>
      </div>

      <div data-tour="list" class="mt-3 rounded-xl">
        <table-mods
          ref="table"
          v-model:filters="filters"
          v-model:sorting="sorting"
          :loading="gameStore.fetchStatus === 'pending' && !draft.totalCount"
          @add-mods="addingMods = true"
        />
      </div>

      <mods-edit-bar />
    </template>

    <div v-else-if="gameStore.fetchStatus !== 'pending'" class="py-12 px-6 border border-dashed border-line-3 rounded-[14px] text-center text-muted">
      <p class="m-0 mb-1.5 text-fg font-semibold">
        {{ gameStore.selectedGame ? $t('mods.empty.noProfileTitle') : $t('mods.empty.noGameTitle') }}
      </p>
      <p class="m-0 mb-3.5">
        {{ gameStore.selectedGame ? $t('mods.empty.noProfileText') : $t('mods.empty.noGameText') }}
      </p>
      <app-button v-if="gameStore.selectedGame" variant="secondary" @click="creating = true">
        {{ $t('profiles.new') }}
      </app-button>
    </div>

    <dialog-add-mods v-model:open="addingMods" />
    <dialog-link-group v-model:open="linking" />
    <dialog-new-profile v-model:open="creating" />
  </div>
</template>

<script setup lang="ts">
import type { SortingState } from '@tanstack/vue-table'
import type { ModFilters } from '~/components/TableMods.vue'

const { t } = useI18n()
const gameStore = useGameStore()
const draft = useDraftStore()

const addingMods = ref(false)
const linking = ref(false)
const creating = ref(false)

const table = useTemplateRef('table')

const filters = ref<ModFilters>({
  status: 'all',
  position: '',
  query: '',
  source: 'all',
  dateFrom: '',
  dateTo: '',
  groups: [],
})
const sorting = ref<SortingState>([
  { id: 'load', desc: false },
])
const showAllLinked = ref(false)

const linked = computed(() => draft.working.groups.flatMap((id) => {
  const group = gameStore.getGroups.find(g => g.id === id)
  return group
    ? [group]
    : []
}))

const linkedShown = computed(() => showAllLinked.value || linked.value.length <= 4
  ? linked.value
  : linked.value.slice(0, 3))

const filterCount = computed(() => {
  const f = filters.value
  return [
    f.status !== 'all',
    !!f.position.trim(),
    !!f.query.trim(),
    f.source !== 'all',
    !!(f.dateFrom || f.dateTo),
    f.groups.length > 0,
  ]
    .filter(Boolean)
    .length
})

const orderHint = computed(() => {
  if (draft.isAuto)
    return t('mods.orderHint.auto')
  return table.value?.canReorder
    ? t('mods.orderHint.custom')
    : t('mods.orderHint.blocked')
})
</script>
