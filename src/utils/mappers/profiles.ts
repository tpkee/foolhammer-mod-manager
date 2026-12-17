import type { ProfileResponseDto, ProfileSaveDto } from '~/api/generated/bindings'
import type { Profile, ProfileEdits } from '~/types/profiles'
import { toMod } from './mods'

export function toProfile(dto: ProfileResponseDto): Profile {
  return {
    ...dto,
    mods: dto.mods.toSorted((a, b) => a.order - b.order).map(toMod),
  }
}

export function toProfileSaveRequest(edits: ProfileEdits): ProfileSaveDto {
  return {
    manualMode: edits.manualMode,
    groups: edits.groups,
    mods: edits.mods.map((mod, i) => ({ name: mod.name, enabled: mod.enabled, order: i + 1 })),
  }
}
