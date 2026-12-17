/** Cover image of a supported game. */
export function gameImage(gameId: string) {
  switch (gameId) {
    case '1142710': // wh3
      return '/images/games/wh3.webp'

    default:
      return null
  }
}
