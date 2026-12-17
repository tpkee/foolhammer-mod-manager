interface TourStep {
  key: string
  target: string | null
}

export const TOUR_STEPS: TourStep[] = [
  { key: 'welcome', target: null },
  { key: 'game', target: 'game' },
  { key: 'profile', target: 'profile' },
  { key: 'list', target: 'list' },
  { key: 'order', target: 'order' },
  { key: 'issues', target: 'list' },
  { key: 'groups', target: 'groups' },
  { key: 'play', target: 'play' },
]

/** The guided tour over the Mods screen. `step` is -1 while the tour is off. */
export const useTourStore = defineStore('tourStore', () => {
  const currentGame = useCurrentGameStore()
  const step = ref(-1)
  const seen = useLocalStorage('tour-seen', false)

  const active = computed(() => step.value >= 0 && step.value < TOUR_STEPS.length)
  const current = computed(() => active.value
    ? TOUR_STEPS[step.value]
    : null)
  const isLast = computed(() => step.value === TOUR_STEPS.length - 1)

  async function start() {
    // Every step points at the Mods page, which only has content once a profile exists
    if (!currentGame.profile)
      return
    await navigateTo('/')
    step.value = 0
  }

  function end() {
    step.value = -1
    seen.value = true
  }

  function next() {
    if (isLast.value)
      end()
    else
      step.value++
  }

  function back() {
    step.value = Math.max(1, step.value - 1)
  }

  return {
    step,
    seen,
    active,
    current,
    isLast,
    start,
    end,
    next,
    back,
  }
})
