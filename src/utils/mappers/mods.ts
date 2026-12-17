import type { ModResponseDto } from '~/api/generated/bindings'
import type { Mod } from '~/types/mods'
import { toDependency } from './packs'

export function toMod(dto: ModResponseDto): Mod {
  return {
    ...dto,
    dependencies: (dto.dependencies ?? []).map(toDependency),
  }
}
