const IS_MAC = typeof navigator !== 'undefined' && /mac/i.test(navigator.userAgent)

/**
 * A keyboard shortcut as the platform writes it: `⌘S` on macOS, `Ctrl+S` on Linux and Windows.
 * `mod` is Command on macOS and Ctrl elsewhere, as the shortcut handlers accept both.
 */
export function formatShortcut(key: string, options: { mod?: boolean, shift?: boolean } = { mod: true }): string {
  const parts = [
    options.mod && (IS_MAC
      ? '⌘'
      : 'Ctrl'),
    options.shift && (IS_MAC
      ? '⇧'
      : 'Shift'),
    key.toUpperCase(),
  ].filter(Boolean)
  return IS_MAC
    ? parts.join('')
    : parts.join('+')
}
