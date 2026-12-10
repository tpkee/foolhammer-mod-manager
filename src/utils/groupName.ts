/** Validation message for a group name, or `''` when it's fine. */
export function groupNameError(name: string, groups: { id: string, name: string }[], ignoreId?: Nullable<string>) {
  const trimmed = name.trim().toLowerCase()
  if (!trimmed)
    return 'Give the group a name.'
  if (groups.some(g => g.id !== ignoreId && g.name.toLowerCase() === trimmed))
    return 'There is already a group with this name.'
  return ''
}
