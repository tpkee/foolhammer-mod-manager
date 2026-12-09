<template>
  <div class="space-y-2.5">
    <app-input v-model="search" placeholder="Search..." type="search" class="w-full block" label="Search" />

    <app-table
      v-model:global-filter="search"
      :data="profiles"
      :get-row-id="getRowId"
    >
      <app-table-column id="select" :span="1" />
      <app-table-column
        id="name"
        header="Name"
        sort-fn="alphanumeric"
        sortable
        searchable
        :span="3"
      >
        <template #default="{ row }: { row: ProfileResponseDto }">
          {{ row.name }}
        </template>
      </app-table-column>
      <app-table-column
        id="activeMods"
        header="Active Mods"
        sortable
        :span="3"
      >
        <template #default="{ row }: { row: ProfileResponseDto }">
          {{ getActiveModsCount.get(row.id) ?? 0 }}
        </template>
      </app-table-column>
      <app-table-column
        id="groups"
        header="Groups"
        sortable
        :span="2"
      >
        <template #default="{ row }: { row: ProfileResponseDto }">
          {{ row.groups?.length ?? 0 }}
        </template>
      </app-table-column>
      <app-table-column id="actions" :span="1" cell-class="text-right" />

      <template #row="{ row }">
        <item-profile
          v-model="gameStore.selectedProfile"
          :row="row"
          :profile="row.original"
          :is-active="row.original.id === gameStore.selectedProfile"
          :game-id="gameId"
        />
      </template>
    </app-table>
  </div>
</template>

<script lang="ts" setup>
import type { ProfileResponseDto } from '~/types/dto/profiles'

// Props
const props = defineProps<{
  profiles: ProfileResponseDto[]
  gameId: string
}>()

// Stores
const gameStore = useGameStore()

// Reactive state
const search = ref('')

// Computed
const getActiveModsCount = computed(() => new Map(props.profiles.map(profile => [
  profile.id,
  profile.mods?.filter(mod => mod?.enabled).length ?? 0,
])))

// Functions
function getRowId(profile: ProfileResponseDto, index: number) {
  return profile.id ?? String(index)
}
</script>
