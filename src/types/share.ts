import type {
  ExportOptions as ExportOptionsDto,
  ExportPreviewDto,
  ExportTarget as ExportTargetDto,
  GroupConflict as GroupConflictDto,
  ImportModDto,
  ImportModStatus as ImportModStatusDto,
  ImportPreviewDto,
  ImportSource as ImportSourceDto,
} from '~/api/generated/bindings'

/** The profile or group to export. */
export type ExportTarget = ExportTargetDto
/** What goes in an export; groups only use `names` and `packs`. */
export type ExportOptions = ExportOptionsDto
export type ExportPreview = ExportPreviewDto

/** Pasted text, or the path of a `.json` / `.zip` file. */
export type ImportSource = ImportSourceDto
export type ImportPreview = ImportPreviewDto
export type ImportMod = ImportModDto
export type ImportModStatus = ImportModStatusDto
/** What to do when an imported group's name is taken. */
export type GroupConflict = GroupConflictDto
