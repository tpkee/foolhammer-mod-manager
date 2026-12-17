/** i18n key of the validation message for a profile name, or `''` when it's fine. */
export function profileNameError(name: string, profiles: { id: string, name: string }[], ignoreId?: Nullable<string>) {
  const trimmed = name.trim().toLowerCase()
  if (!trimmed)
    return 'validation.profileName.required'
  if (profiles.some(p => p.id !== ignoreId && p.name.toLowerCase() === trimmed))
    return 'validation.profileName.taken'
  return ''
}
