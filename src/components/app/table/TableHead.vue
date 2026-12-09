<template>
  <thead class="bg-gray-800">
    <tr v-for="group in table.getHeaderGroups()" :key="group.id">
      <th
        v-for="header in group.headers"
        :key="header.id"
        scope="col"
        class="p-2.5 font-normal"
        :class="header.column.columnDef.meta?.headerClass"
        :aria-sort="getAriaSort(header.column)"
      >
        <template v-if="!header.isPlaceholder">
          <button
            v-if="header.column.getCanSort()"
            type="button"
            class="inline-flex items-center gap-1.5 cursor-pointer hover:text-white transition-colors"
            @click="header.column.toggleSorting()"
          >
            <FlexRender :header="header" />
            <IconMiArrowUp v-if="header.column.getIsSorted() === 'asc'" class="size-4 shrink-0" />
            <IconMiArrowDown v-else-if="header.column.getIsSorted() === 'desc'" class="size-4 shrink-0" />
            <IconMiSort v-else class="size-4 shrink-0 text-gray-500" />
          </button>
          <FlexRender v-else :header="header" />
        </template>
      </th>
    </tr>
  </thead>
</template>

<script lang="ts" setup generic="T extends RowData">
import type { RowData } from '@tanstack/vue-table'
import type { AppColumn, AppTable } from '~/utils/table'
import { FlexRender } from '@tanstack/vue-table'

defineProps<{ table: AppTable<T> }>()

function getAriaSort(column: AppColumn<T>) {
  if (!column.getCanSort())
    return undefined
  const sorted = column.getIsSorted()
  if (sorted === 'asc')
    return 'ascending'
  if (sorted === 'desc')
    return 'descending'
  return 'none'
}
</script>
