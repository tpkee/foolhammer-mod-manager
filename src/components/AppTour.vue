<template>
  <!-- Step 0: welcome -->
  <app-modal
    :open="tour.step === 0"
    :width="480"
    :padded="false"
    :close-on-backdrop="false"
    slotted-description
    content-class="!border-accent-border !rounded-[18px]"
    @update:open="(open: boolean) => !open && tour.end()"
    @close-auto-focus="(event: Event) => tour.active && event.preventDefault()"
  >
    <div class="p-7 flex flex-col gap-3.5">
      <img src="/app-icon.png" alt="" class="size-12 rounded-xl">
      <DialogTitle class="m-0 text-[22px] font-semibold tracking-[-0.01em]">
        {{ $t('tour.steps.welcome.title') }}
      </DialogTitle>
      <DialogDescription class="m-0 text-fg-2">
        {{ $t('tour.steps.welcome.body') }}
      </DialogDescription>
      <div class="flex gap-2.5 justify-end mt-1.5">
        <app-button variant="secondary" @click="tour.end()">
          {{ $t('tour.skipForNow') }}
        </app-button>
        <app-button @click="tour.next()">
          {{ $t('tour.showMeAround') }}
        </app-button>
      </div>
    </div>
  </app-modal>

  <!-- Steps 1+: spotlight and step card -->
  <Teleport v-if="tour.active && tour.step > 0" to="body">
    <!-- Block clicks on the page while the tour runs -->
    <div aria-hidden="true" class="fixed inset-0 z-[60]" />
    <div
      aria-hidden="true"
      class="fixed z-[60] pointer-events-none rounded-xl transition-all duration-200 motion-reduce:transition-none"
      :class="rect ? 'shadow-[0_0_0_2px_var(--color-focus),0_0_0_4000px_rgba(4,5,8,.74)]' : 'inset-0 bg-[rgba(4,5,8,.74)]'"
      :style="rect ? { top: `${rect.top}px`, left: `${rect.left}px`, width: `${rect.width}px`, height: `${rect.height}px` } : undefined"
    />

    <div
      role="dialog"
      aria-labelledby="tour-step-title"
      aria-describedby="tour-step-body"
      class="fixed right-6 bottom-6 z-[61] w-[min(360px,calc(100%-48px))] p-[18px] flex flex-col gap-2.5 bg-panel border border-accent-border rounded-2xl shadow-dialog animate-fade"
    >
      <div class="flex items-center gap-2">
        <span class="flex-1 text-xs font-semibold text-accent-fg">
          {{ $t('tour.stepOf', { step: tour.step, total: TOUR_STEPS.length - 1 }) }}
        </span>
        <button
          type="button"
          class="px-2 py-1 rounded-md text-xs text-muted hover:bg-hover"
          @click="tour.end()"
        >
          {{ $t('tour.skip') }}
        </button>
      </div>
      <h2 id="tour-step-title" class="m-0 text-[17px] font-semibold">
        {{ $t(`tour.steps.${tour.current?.key}.title`) }}
      </h2>
      <p id="tour-step-body" class="m-0 text-[13px] text-fg-2">
        {{ $t(`tour.steps.${tour.current?.key}.body`) }}
      </p>
      <div class="flex items-center gap-2 mt-1">
        <div aria-hidden="true" class="flex flex-1 gap-1">
          <span
            v-for="i in TOUR_STEPS.length - 1"
            :key="i"
            class="h-1 rounded-sm transition-[width] duration-200 motion-reduce:transition-none"
            :class="i === tour.step ? 'w-[18px] bg-focus' : 'w-2 bg-line-dashed'"
          />
        </div>
        <app-button v-if="tour.step > 1" variant="secondary" size="sm" @click="tour.back()">
          {{ $t('tour.back') }}
        </app-button>
        <app-button ref="nextButton" size="sm" @click="tour.next()">
          {{ tour.isLast ? $t('tour.finish') : $t('tour.next') }}
        </app-button>
      </div>
    </div>
  </Teleport>
</template>

<script lang="ts" setup>
interface Rect {
  top: number
  left: number
  width: number
  height: number
}

const PAD = 4

const tour = useTourStore()
const gameStore = useGameStore()
const settingsStore = useSettingsStore()

const rect = ref<Nullable<Rect>>(null)
const nextButton = useTemplateRef<{ $el: HTMLElement }>('nextButton')

function findTarget() {
  const target = tour.current?.target
  return target
    ? document.querySelector<HTMLElement>(`[data-tour="${target}"]`)
    : null
}

// The element the spotlight follows; re-queried on every measure so a remounted target is picked up
const targetEl = shallowRef<Nullable<HTMLElement>>(null)

function measure() {
  const el = tour.active && tour.step > 0
    ? findTarget()
    : null
  targetEl.value = el
  if (!el) {
    rect.value = null
    return
  }
  const box = el.getBoundingClientRect()
  rect.value = {
    top: box.top - PAD,
    left: box.left - PAD,
    width: box.width + PAD * 2,
    height: box.height + PAD * 2,
  }
}

watch(() => tour.step, async (step) => {
  if (step <= 0)
    return
  await nextTick()
  measure()
  nextButton.value?.$el.focus()
}, { flush: 'post' })

// Every target sits at the top of the Mods page, so pin the page there while the tour runs.
// Scrolling would slide targets under the sticky top bar and away from the spotlight.
const scrollLocked = useScrollLock(document.documentElement)
watch(() => tour.active, (active) => {
  if (active)
    window.scrollTo({ top: 0 })
  scrollLocked.value = active
}, { immediate: true })

// Keep the spotlight on its target while the layout moves (resize, scroll, sidebar collapse)
useResizeObserver(targetEl, measure)
// Targets can be swapped out by a re-render (profile switch, mods loading)
useMutationObserver(
  computed(() => tour.active && tour.step > 0
    ? document.body
    : null),
  measure,
  { childList: true, subtree: true },
)
useEventListener(window, 'resize', measure)
useEventListener(window, 'scroll', measure, { capture: true, passive: true })

onKeyStroke('Escape', () => {
  if (tour.active && tour.step > 0)
    tour.end()
})

// First run: start once setup is done and a profile is there to show.
// Never while the setup wizard is up; its Finish starts the tour on a fresh install.
watch(() => !!gameStore.getProfile && settingsStore.settings?.setupCompleted === true, (ready) => {
  if (ready && !tour.seen && !tour.active)
    tour.start()
}, { immediate: true })
</script>
