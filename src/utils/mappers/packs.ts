import type { PackResponseDto } from '~/api/generated/bindings'
import type { Dependency, Pack } from '~/types/packs'

export function toDependency([loadBefore, name]: [boolean, string]): Dependency {
  return { loadBefore, name }
}

export function toPack(dto: PackResponseDto): Pack {
  return {
    ...dto,
    dependencies: dto.dependencies.map(toDependency),
  }
}

export function toPacks(dtos: PackResponseDto[]): Pack[] {
  return dtos.map(toPack)
}
