export interface AppColumnMeta {
  /** Relative width, like a grid column span. Defaults to 1. Ignored when a table has fixed `width`s. */
  span?: number
  /** Fixed CSS width (e.g. `52px`). Columns without one share the remaining space. */
  width?: string
  headerClass?: string
  cellClass?: string
  hidden?: boolean
  /** The `#header` slot renders its own sort control. */
  customHeader?: boolean
}
