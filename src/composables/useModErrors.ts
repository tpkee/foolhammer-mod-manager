import type { ModResponseDto } from '~/types/dto'

interface ModErrorInput {
  mods: ModResponseDto[]
  /** Load position of each mod, 0-based. */
  positions: Map<string, number>
}

/**
 * Problems for each mod in the working list:
 * - `missing_file`: the pack is gone from disk
 * - `missing_dependency`: a required pack isn't in the profile
 * - `dependency_disabled`: a required pack is in the profile but turned off
 * - `dependency_order`: a required pack must load first but loads later
 *
 * Dependencies are `[loadBefore, name]`; only `loadBefore` ones have an order constraint.
 */
export function useModErrors(
  input: MaybeRefOrGetter<ModErrorInput>,
): ComputedRef<Map<string, ModError[]>> {
  const { t } = useI18n()

  return computed(() => {
    const { mods, positions } = toValue(input)
    const errors = new Map<string, ModError[]>()
    const byName = new Map(mods.map(mod => [mod.name, mod]))

    const push = (name: string, error: ModError) => {
      const bucket = errors.get(name) ?? []
      bucket.push(error)
      errors.set(name, bucket)
    }

    for (const mod of mods) {
      if (!mod.canEnable) {
        push(mod.name, {
          type: 'missing_file',
          label: t('modErrors.missingFile.label'),
          pack: mod.name,
          text: t('modErrors.missingFile.text'),
        })
      }

      if (!mod.enabled || !mod.dependencies?.length)
        continue

      for (const [loadBefore, depName] of mod.dependencies) {
        const match = resolveDependencyName(depName, byName)
        const dep = match
          ? byName.get(match)
          : undefined

        if (!dep) {
          push(mod.name, {
            type: 'missing_dependency',
            label: t('modErrors.missingDependency.label'),
            pack: depName,
            text: t('modErrors.missingDependency.text', { name: depName }),
          })
          continue
        }

        if (!dep.enabled) {
          push(mod.name, {
            type: 'dependency_disabled',
            label: t('modErrors.dependencyDisabled.label'),
            pack: dep.name,
            text: t('modErrors.dependencyDisabled.text', { name: dep.name }),
          })
          continue
        }

        const depPos = positions.get(dep.name)
        const thisPos = positions.get(mod.name)
        if (loadBefore && depPos != null && thisPos != null && depPos > thisPos) {
          push(mod.name, {
            type: 'dependency_order',
            label: t('modErrors.dependencyOrder.label'),
            pack: dep.name,
            text: t('modErrors.dependencyOrder.text', { name: dep.name }),
          })
        }
      }
    }

    return errors
  })
}

/** Matches a dependency name with or without its `.pack` extension. */
function resolveDependencyName(depName: string, names: { has: (name: string) => boolean }): string | undefined {
  const candidates = depName.endsWith('.pack')
    ? [
        depName,
        depName.slice(0, -5),
      ]
    : [depName, `${depName}.pack`]
  return candidates.find(name => names.has(name))
}
