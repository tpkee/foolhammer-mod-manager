/** `t()` for code outside component setup (stores, utils), where `useI18n()` isn't available. */
export function staticTranslation(key: string, params: Record<string, unknown> = {}) {
  return useNuxtApp().$i18n.t(key, params)
}
