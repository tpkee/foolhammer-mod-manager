/** i18n key of the validation message for a group name, or `''` when it's fine. */
export function groupNameError(name: string, groups: { id: string, name: string }[], ignoreId?: Nullable<string>) {
  const trimmed = name.trim().toLowerCase()
  if (!trimmed)
    return 'validation.groupName.required'
  if (groups.some(g => g.id !== ignoreId && g.name.toLowerCase() === trimmed))
    return 'validation.groupName.taken'
  return ''
}
