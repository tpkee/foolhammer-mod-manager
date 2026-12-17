import type { Dependency } from './packs'
import type { ModResponseDto } from '~/api/generated/bindings'

/** A mod of a profile. */
export interface Mod extends Omit<ModResponseDto, 'dependencies'> {
  dependencies: Dependency[]
}
