<script lang="ts" setup generic="T extends RowData = any">
import type { FilterFnOption, RowData, SortFnOption } from '@tanstack/vue-table'
import type { AppColumn, AppColumnDef, AppTableFeatures } from '~/utils/table'
import { Fragment, h } from 'vue'
import { appTableKey, getSlotValue } from '~/utils/table'

defineOptions({
  render: () => null,
})

const props = defineProps<{
  id: string
  header?: string
  /** Clickable header sorting. */
  sortable?: boolean
  sortFn?: SortFnOption<AppTableFeatures, T>
  filterFn?: FilterFnOption<AppTableFeatures, T>
  /** Included in the table's global search. */
  searchable?: boolean
  /** Hides the column (it can still be sorted, filtered and searched). */
  hidden?: boolean
  span?: number
  /** Fixed CSS width, e.g. `52px`. */
  width?: string
  headerClass?: string
  cellClass?: string
}>()

const slots = defineSlots<{
  default?: (props: { row: T }) => any
  header?: (props: { column: AppColumn<T> }) => any
}>()

const context = inject(appTableKey, null)
if (!context)
  throw new Error('<app-table-column> must be used inside <app-table>')
const { registerColumn } = context

const def = computed(() => {
  const column: Record<string, unknown> = {
    id: props.id,
    header: slots.header
      ? (ctx: { column: AppColumn<T> }) => h(Fragment, slots.header!({ column: ctx.column }))
      : (props.header ?? ''),
    cell: (ctx: { row: { original: T } }) => slots.default
      ? h(Fragment, slots.default({ row: ctx.row.original }))
      : '',
    enableSorting: props.sortable,
    enableGlobalFilter: props.searchable,
    meta: {
      span: props.span,
      width: props.width,
      customHeader: !!slots.header,
      headerClass: props.headerClass,
      cellClass: props.cellClass,
      hidden: props.hidden,
    },
  }

  if (slots.default)
    column.accessorFn = (row: T) => getSlotValue(slots.default!({ row }))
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
