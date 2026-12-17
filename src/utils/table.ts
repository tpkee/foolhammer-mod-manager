import type { Column, ColumnDef, Row, RowData, Table } from '@tanstack/vue-table'
import type { ComputedRef, InjectionKey, VNodeArrayChildren, VNodeChild } from 'vue'
import type { AppColumnMeta } from '~/types/common/AppTable'
import {
  columnFilteringFeature,
  columnVisibilityFeature,
  createFilteredRowModel,
  createSortedRowModel,
  filterFn_arrIncludesSome,
  filterFn_equals,
  filterFn_equalsString,
  filterFn_includesString,
  filterFn_inDateRange,
  filterFn_inNumberRange,
  globalFilteringFeature,
  metaHelper,
  rowSortingFeature,
  sortFn_alphanumeric,
  sortFn_basic,
  sortFn_datetime,
  sortFn_text,
  tableFeatures,
} from '@tanstack/vue-table'
import { Comment, isVNode } from 'vue'

/** Shared feature registry for every `<app-table>`. */
export const appTableFeatures = tableFeatures({
  columnVisibilityFeature,
  columnFilteringFeature,
  globalFilteringFeature,
  rowSortingFeature,
  filteredRowModel: createFilteredRowModel(),
  sortedRowModel: createSortedRowModel(),
  filterFns: {
    includesString: filterFn_includesString,
    equals: filterFn_equals,
    equalsString: filterFn_equalsString,
    inNumberRange: filterFn_inNumberRange,
    inDateRange: filterFn_inDateRange,
    arrIncludesSome: filterFn_arrIncludesSome,
  },
  sortFns: {
    basic: sortFn_basic,
    text: sortFn_text,
    alphanumeric: sortFn_alphanumeric,
    datetime: sortFn_datetime,
  },
  columnMeta: metaHelper<AppColumnMeta>(),
})

export type AppTableFeatures = typeof appTableFeatures
export type AppTable<T extends RowData> = Table<AppTableFeatures, T>
export type AppRow<T extends RowData> = Row<AppTableFeatures, T>
export type AppColumn<T extends RowData> = Column<AppTableFeatures, T, unknown>
export type AppColumnDef<T extends RowData> = ColumnDef<AppTableFeatures, T, any>

export interface AppTableContext {
  table: AppTable<any>
  /** Returns the function that unregisters the column. */
  registerColumn: (def: ComputedRef<AppColumnDef<any>>, anchor: Node) => () => void
}

/** Provided by `<app-table>` to its `<app-table-column>` children. */
export const appTableKey: InjectionKey<AppTableContext> = Symbol('AppTable')

export function getSlotValue(nodes: VNodeArrayChildren): string | number {
  const text = collectText(nodes).trim()
  const number = Number(text)
  return text !== '' && Number.isFinite(number)
    ? number
    : text
}

function collectText(children: VNodeArrayChildren | VNodeChild): string {
  if (children == null || typeof children === 'boolean')
    return ''
  if (typeof children === 'string' || typeof children === 'number')
    return String(children)
  if (Array.isArray(children))
    return children.map(collectText).join('')
  if (isVNode(children)) {
    if (children.type === Comment)
      return ''
    return collectText(children.children as VNodeArrayChildren | VNodeChild)
  }
  return ''
}
