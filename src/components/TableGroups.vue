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
        sort-fn="alphanumeric"
        sortable
        searchable
        :span="7"
      >
        <template #default="{ row }: { row: GroupResponseDto }">
          {{ row.name }}
        </template>
      </app-table-column>
      <app-table-column
        id="mods"
        header="Mods"
        sortable
        :span="4"
      >
        <template #default="{ row }: { row: GroupResponseDto }">
          {{ row.mods?.length ?? 0 }}
        </template>
      </app-table-column>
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
</script>
