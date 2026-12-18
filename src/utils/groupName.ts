/** i18n key of the validation message for a group name, or `''` when it's fine. */
export function groupNameError(name: string, groups: { id: string, name: string }[], ignoreId?: Nullable<string>) {
  const trimmed = name.trim().toLowerCase()
  if (!trimmed)
    return 'validation.groupName.required'
  if (groups.some(g => g.id !== ignoreId && g.name.toLowerCase() === trimmed))
    return 'validation.groupName.taken'
  return ''
}

/** The name an imported group gets instead of a taken one: `Name (2)`, `Name (3)`… Same as the backend. */
export function freeGroupName(name: string, groups: { name: string }[]) {
  const trimmed = name.trim()
  const taken = new Set(groups.map(g => g.name.trim().toLowerCase()))
  let candidate = trimmed
  for (let n = 2; taken.has(candidate.toLowerCase()); n++)
    candidate = `${trimmed} (${n})`
  return candidate
}
