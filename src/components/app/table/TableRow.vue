<template>
  <tr class="border-b border-gray-800 last:border-0">
    <td
      v-for="cell in row.getVisibleCells()"
      :key="cell.id"
      class="p-2.5 align-middle"
      :class="cell.column.columnDef.meta?.cellClass"
    >
      <slot :name="cell.column.id" :cell="cell" :row="row">
        <FlexRender :cell="cell" />
      </slot>
    </td>
  </tr>
</template>

<script lang="ts" setup generic="T extends RowData">
import type { RowData } from '@tanstack/vue-table'
import type { AppRow } from '~/utils/table'
import { FlexRender } from '@tanstack/vue-table'

defineProps<{ row: AppRow<T> }>()
</script>
