/** Validation message for a profile name, or `''` when it's fine. */
export function profileNameError(name: string, profiles: { id: string, name: string }[], ignoreId?: Nullable<string>) {
  const trimmed = name.trim().toLowerCase()
  if (!trimmed)
    return staticTranslation('validation.profileName.required')
  if (profiles.some(p => p.id !== ignoreId && p.name.toLowerCase() === trimmed))
    return staticTranslation('validation.profileName.taken')
  return ''
}
