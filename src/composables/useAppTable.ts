import type { RowData } from '@tanstack/vue-table'
import type { ComputedRef, InjectionKey } from 'vue'
import type { AppColumnDef, AppTable } from '~/utils/table'

type UnregisterColumn = () => void

interface AppTableContext {
  table: AppTable<any>
  registerColumn: (def: ComputedRef<AppColumnDef<any>>, anchor: Node) => UnregisterColumn
}

interface ColumnEntry {
  def: ComputedRef<AppColumnDef<any>>
  anchor: Node
}

const AppTableKey: InjectionKey<AppTableContext> = Symbol('AppTable')

/**
 * Collects the `<app-table-column>` children of a table, in template order.
 * Columns register once mounted and are inserted by DOM position, so columns toggled with `v-if` land in the right place.
 */
export function createColumnRegistry<T extends RowData>() {
  const entries = shallowRef<ColumnEntry[]>([])

  function registerColumn(def: ComputedRef<AppColumnDef<any>>, anchor: Node): UnregisterColumn {
    const entry: ColumnEntry = { def, anchor }
    const next = entries.value.findIndex(e => anchor.compareDocumentPosition(e.anchor) & Node.DOCUMENT_POSITION_FOLLOWING)
    entries.value = next === -1
      ? [...entries.value, entry]
      : entries.value.toSpliced(next, 0, entry)
    return () => {
      entries.value = entries.value.filter(e => e !== entry)
    }
  }

  const columns = computed(() => entries.value.map(entry => entry.def.value) as unknown as AppColumnDef<T>[])

  return { columns, registerColumn }
}

export function provideAppTable(context: AppTableContext) {
  provide(AppTableKey, context)
}

export function injectAppTable(): AppTableContext {
  const context = inject(AppTableKey, null)
  if (!context)
    throw new Error('injectAppTable() must be used inside <app-table>')
  return context
}
