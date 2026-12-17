import type { Mod } from './mods'
import type { ProfileResponseDto } from '~/api/generated/bindings'

/** A profile with its resolved mods, in load order. */
export interface Profile extends Omit<ProfileResponseDto, 'mods'> {
  mods: Mod[]
}

export interface ProfileEdits {
  manualMode: boolean
  groups: string[]
  /** In load order. */
  mods: Pick<Mod, 'name' | 'enabled'>[]
}
