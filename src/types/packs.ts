import type { PackResponseDto } from '~/api/generated/bindings'

/** A pack another pack needs; with `loadBefore`, it must also load first. */
export interface Dependency {
  loadBefore: boolean
  name: string
}

export interface Pack extends Omit<PackResponseDto, 'dependencies'> {
  dependencies: Dependency[]
}
