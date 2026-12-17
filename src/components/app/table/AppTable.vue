<template>
  <div class="border border-line rounded-xl bg-table overflow-x-auto">
    <!-- <app-table-column> children: render nothing, only register their column -->
    <slot />

    <table class="table-fixed border-collapse text-left w-full min-w-[720px]">
      <colgroup>
        <col
          v-for="column in visibleColumns"
          :key="column.id"
          :style="{ width: getColumnWidth(column) }"
        >
      </colgroup>

      <app-table-head :table="table">
        <template v-if="$slots.filters" #filters>
          <slot name="filters" />
        </template>
      </app-table-head>

      <transition mode="out-in">
        <app-table-skeleton
          v-if="loading"
          key="skeleton"
          :columns="visibleColumns"
          :rows="8"
        />
        <tbody v-else key="rows">
          <template v-for="(row, index) in rows" :key="row.id">
            <slot name="row" :row="row" :index="index">
              <app-table-row :row="row" />
            </slot>
          </template>
          <tr v-if="!rows.length">
            <td :colspan="visibleColumns.length" class="px-5 py-10 text-center text-muted">
              <slot name="empty">
                {{ $t('common.noResults') }}
              </slot>
            </td>
          </tr>
        </tbody>
      </transition>
    </table>
  </div>
</template>

<script lang="ts" setup generic="T extends RowData">
import type {
  ColumnFiltersState,
  ColumnVisibilityState,
  FilterFnOption,
  RowData,
  SortingState,
} from '@tanstack/vue-table'
import type { ComputedRef } from 'vue'
import type { AppColumnDef, AppRow, AppTable, AppTableFeatures } from '~/utils/table'
import { functionalUpdate, useTable } from '@tanstack/vue-table'
import { appTableFeatures, appTableKey } from '~/utils/table'

const props = defineProps<{
  data: T[]
  loading?: boolean
  getRowId?: (row: T, index: number) => string
  globalFilterFn?: FilterFnOption<AppTableFeatures, T>
}>()

defineSlots<{
  /** `<app-table-column>` declarations. */
  default?: () => any
  row?: (props: { row: AppRow<T>, index: number }) => any
  /** Cells of an extra header row (one `<th>` per visible column). */
  filters?: () => any
  empty?: () => any
}>()

const sorting = defineModel<SortingState>('sorting', {
  default: () => [],
})
const globalFilter = defineModel<string>('globalFilter', { default: '' })
const columnFilters = defineModel<ColumnFiltersState>('columnFilters', {
  default: () => [],
})

// `<app-table-column>` children register here, in template order: they're inserted by DOM
// position, so columns toggled with `v-if` land in the right place
const entries = shallowRef<{ def: ComputedRef<AppColumnDef<any>>, anchor: Node }[]>([])

function registerColumn(def: ComputedRef<AppColumnDef<any>>, anchor: Node) {
  const entry = { def, anchor }
  const next = entries.value.findIndex(e => anchor.compareDocumentPosition(e.anchor) & Node.DOCUMENT_POSITION_FOLLOWING)
  entries.value = next === -1
    ? [...entries.value, entry]
    : entries.value.toSpliced(next, 0, entry)
  return () => {
    entries.value = entries.value.filter(e => e !== entry)
  }
}

const columns = computed(() => entries.value.map(entry => entry.def.value) as unknown as AppColumnDef<T>[])

const columnVisibility = computed<ColumnVisibilityState>(() => Object.fromEntries(
  columns.value.map(column => [column.id, !column.meta?.hidden]),
))

const table = useTable({
  features: appTableFeatures,
  data: toRef(props, 'data'),
  columns,
  getRowId: props.getRowId,
  globalFilterFn: props.globalFilterFn ?? 'includesString',
  enableMultiSort: false,
  enableSortingRemoval: false,
  sortDescFirst: false,
  state: computed(() => ({
    sorting: sorting.value,
    globalFilter: globalFilter.value,
    columnFilters: columnFilters.value,
    columnVisibility: columnVisibility.value,
  })),
  onSortingChange: (updater) => {
    sorting.value = functionalUpdate(updater, sorting.value)
  },
  onGlobalFilterChange: (updater) => {
    globalFilter.value = functionalUpdate(updater, globalFilter.value)
  },
  onColumnFiltersChange: (updater) => {
    columnFilters.value = functionalUpdate(updater, columnFilters.value)
  },
})

// The context is shared by every row type, so it is typed loosely (TanStack generics are invariant).
provide(appTableKey, {
  table: table as unknown as AppTable<any>,
  registerColumn,
})

const visibleColumns = computed(() => table.getVisibleLeafColumns())
const totalSpan = computed(() => visibleColumns.value.reduce((acc, col) => acc + (col.columnDef.meta?.span ?? 1), 0))
const hasFixedWidths = computed(() => visibleColumns.value.some(col => col.columnDef.meta?.width))

function getColumnWidth(column: (typeof visibleColumns.value)[number]) {
  const meta = column.columnDef.meta
  if (hasFixedWidths.value)
    return meta?.width
  return `${((meta?.span ?? 1) / totalSpan.value) * 100}%`
}
const rows = computed(() => table.getRowModel().rows)

defineExpose({ table })
</script>

<style scoped>
.v-enter-active,
.v-leave-active {
  transition: opacity 0.25s ease;
}

.v-enter-from,
.v-leave-to {
  opacity: 0;
}
</style>
