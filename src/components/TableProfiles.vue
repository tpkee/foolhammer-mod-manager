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
        accessor="name"
        sort-fn="alphanumeric"
        sortable
        searchable
        :span="3"
      />
      <app-table-column
        id="activeMods"
        header="Active Mods"
        :accessor="countActiveMods"
        sortable
        :span="3"
      />
      <app-table-column
        id="groups"
        header="Groups"
        :accessor="countGroups"
        sortable
        :span="2"
      />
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
defineProps<{
  profiles: ProfileResponseDto[]
  gameId: string
}>()

// Stores
const gameStore = useGameStore()

// Reactive state
const search = ref('')

// Functions
function getRowId(profile: ProfileResponseDto, index: number) {
  return profile.id ?? String(index)
}

function countActiveMods(profile: ProfileResponseDto) {
  return profile.mods?.filter(m => m?.enabled).length ?? 0
}

function countGroups(profile: ProfileResponseDto) {
  return profile.groups?.length ?? 0
}
</script>
