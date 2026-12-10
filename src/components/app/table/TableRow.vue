<template>
  <tr class="border-b border-row-line last:border-0 hover:bg-row-hover">
    <td
      v-for="cell in row.getVisibleCells()"
      :key="cell.id"
      class="py-2 px-[5px] first:pl-3.5 last:pr-3.5 align-middle"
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
