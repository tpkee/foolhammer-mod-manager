<template>
  <thead class="bg-table-head text-xs font-medium text-muted-2">
    <tr v-for="group in table.getHeaderGroups()" :key="group.id" class="border-b border-line">
      <th
        v-for="header in group.headers"
        :key="header.id"
        scope="col"
        class="py-1.5 px-[5px] first:pl-3.5 last:pr-3.5 font-medium"
        :class="header.column.columnDef.meta?.headerClass"
        :aria-sort="getAriaSort(header.column)"
      >
        <template v-if="!header.isPlaceholder">
          <button
            v-if="header.column.getCanSort() && !header.column.columnDef.meta?.customHeader"
            type="button"
            class="-ml-1.5 px-1.5 py-1 rounded-md hover:bg-hover inline-flex items-center gap-1"
            :class="header.column.getIsSorted() ? 'text-fg font-semibold' : 'text-muted-2'"
            @click="header.column.toggleSorting()"
          >
            <FlexRender :header="header" />
            <IconMiArrowUp v-if="header.column.getIsSorted() === 'asc'" aria-hidden="true" class="size-3.5" />
            <IconMiArrowDown v-else-if="header.column.getIsSorted() === 'desc'" aria-hidden="true" class="size-3.5" />
          </button>
          <FlexRender v-else :header="header" />
        </template>
      </th>
    </tr>
    <tr v-if="$slots.filters" class="bg-table-filter border-b border-line">
      <slot name="filters" />
    </tr>
  </thead>
</template>

<script lang="ts" setup generic="T extends RowData">
import type { RowData } from '@tanstack/vue-table'
import type { AppColumn, AppTable } from '~/utils/table'
import { FlexRender } from '@tanstack/vue-table'

defineProps<{ table: AppTable<T> }>()

defineSlots<{
  filters?: () => any
}>()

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
