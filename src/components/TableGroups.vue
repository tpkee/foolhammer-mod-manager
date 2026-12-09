<template>
  <div class="space-y-2.5">
    <app-input v-model="search" placeholder="Search..." type="search" class="w-full block" label="Search" />

    <app-table
      v-model:global-filter="search"
      :data="groups"
      :get-row-id="getRowId"
    >
      <app-table-column
        id="name"
        header="Name"
        accessor="name"
        sort-fn="alphanumeric"
        sortable
        searchable
        :span="7"
      />
      <app-table-column
        id="mods"
        header="Mods"
        :accessor="countMods"
        sortable
        :span="4"
      />
      <app-table-column id="actions" :span="1" cell-class="text-right" />

      <template #row="{ row }">
        <item-group
          :row="row"
          :group="row.original"
          :game-id="gameId"
        />
      </template>
    </app-table>
  </div>
</template>

<script lang="ts" setup>
import type { GroupResponseDto } from '~/types/dto'

defineProps<{
  groups: GroupResponseDto[]
  gameId: string
}>()

const search = ref('')

function getRowId(group: GroupResponseDto, index: number) {
  return group.id ?? String(index)
}

function countMods(group: GroupResponseDto) {
  return group.mods?.length ?? 0
}
</script>
