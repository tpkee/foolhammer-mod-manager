type ErrorType = 'missing_file' | 'missing_dependency' | 'dependency_disabled' | 'dependency_order'

interface ModError {
  type: ErrorType
  /** Short label, e.g. "Missing dependency". */
  label: string
  /** The pack this problem is about (the mod itself or its dependency). */
  pack: string
  /** One-sentence explanation. */
  text: string
}
