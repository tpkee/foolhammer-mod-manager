/** Validation message for a profile name, or `''` when it's fine. */
export function profileNameError(name: string, profiles: { id: string, name: string }[], ignoreId?: Nullable<string>) {
  const trimmed = name.trim().toLowerCase()
  if (!trimmed)
    return 'Give the profile a name.'
  if (profiles.some(p => p.id !== ignoreId && p.name.toLowerCase() === trimmed))
    return 'There is already a profile with this name.'
  return ''
}
