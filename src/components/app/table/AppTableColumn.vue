<script lang="ts" setup generic="T extends RowData">
import type { FilterFnOption, RowData, SortFnOption } from '@tanstack/vue-table'
import type { AppColumn, AppColumnDef, AppRow, AppTableFeatures } from '~/utils/table'

// Renders nothing: it only registers its column on the parent <app-table>.
defineOptions({
  render: () => null,
})

const props = defineProps<{
  id: string
  header?: string
  /** A key of the row, or a function returning the cell value. Omit for display-only columns. */
  accessor?: string | ((row: T) => unknown)
  /** Clickable header sorting. */
  sortable?: boolean
  sortFn?: SortFnOption<AppTableFeatures, T>
  filterFn?: FilterFnOption<AppTableFeatures, T>
  /** Included in the table's global search. */
  searchable?: boolean
  /** Hides the column (it can still be sorted, filtered and searched). */
  hidden?: boolean
  span?: number
  headerClass?: string
  cellClass?: string
}>()

const slots = defineSlots<{
  /** Cell content. Defaults to the accessor value. */
  default?: (props: { row: AppRow<T>, value: unknown }) => any
  header?: (props: { column: AppColumn<T> }) => any
}>()

const { registerColumn } = injectAppTable()

const def = computed(() => {
  const column: Record<string, unknown> = {
    id: props.id,
    header: slots.header
      ? (ctx: { column: AppColumn<T> }) => slots.header!({ column: ctx.column })
      : (props.header ?? ''),
    cell: slots.default
      ? (ctx: { row: AppRow<T>, getValue: () => unknown }) => slots.default!({
          row: ctx.row,
          value: ctx.getValue(),
        })
      : (ctx: { getValue: () => unknown }) => String(ctx.getValue() ?? ''),
    enableSorting: props.sortable,
    enableGlobalFilter: props.searchable,
    meta: {
      span: props.span,
      headerClass: props.headerClass,
      cellClass: props.cellClass,
      hidden: props.hidden,
    },
  }

  if (typeof props.accessor === 'function')
    column.accessorFn = props.accessor
  else if (props.accessor)
    column.accessorKey = props.accessor
  if (props.sortFn)
    column.sortFn = props.sortFn
  if (props.filterFn)
    column.filterFn = props.filterFn

  return column as unknown as AppColumnDef<T>
})

const instance = getCurrentInstance()!
let unregister: Nullable<() => void> = null

onMounted(() => {
  unregister = registerColumn(def, instance.vnode.el as Node)
})
onBeforeUnmount(() => unregister?.())
</script>
