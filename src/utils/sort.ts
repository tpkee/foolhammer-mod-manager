export function compareModNames(a: string, b: string): number {
  const aLetters = a.toLowerCase()
  const bLetters = b.toLowerCase()

  const aLen = aLetters.length
  const bLen = bLetters.length
  const totalLen = Math.max(aLen, bLen)

  for (let i = 0; i < totalLen; i++) {
    if (i === aLen)
      return 1
    if (i === bLen)
      return -1

    const aCode = aLetters.charCodeAt(i)
    const bCode = bLetters.charCodeAt(i)

    if (aCode < bCode)
      return -1
    if (aCode > bCode)
      return 1
  }

  return 0
}

/**
 * Repositions `moved` inside `full` so it keeps the same neighbours it has in
 * `subset` (a filtered view of `full`, already reordered). Items of `full` that
 * are not in `subset` keep their relative position. Returns a new array.
 */
export function moveWithinSubset(full: string[], subset: string[], moved: string): string[] {
  const index = subset.indexOf(moved)
  if (index === -1 || !full.includes(moved))
    return full

  const result = full.filter(name => name !== moved)
  const before = subset[index - 1]
  const after = subset[index + 1]

  if (before !== undefined)
    result.splice(result.indexOf(before) + 1, 0, moved)
  else if (after !== undefined)
    result.splice(result.indexOf(after), 0, moved)
  else
    return full

  return result
}
