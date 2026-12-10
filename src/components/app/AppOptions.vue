<template>
  <DropdownMenuRoot v-model:open="isOpen">
    <DropdownMenuTrigger as-child>
      <slot name="trigger" :is-open="isOpen">
        <button
          type="button"
          class="size-[30px] grid place-items-center rounded-[7px] text-muted-2 hover:bg-hover data-[state=open]:bg-hover"
          :aria-label="label ?? $t('common.actions')"
        >
          <svg aria-hidden="true" width="16" height="16" viewBox="0 0 24 24" fill="currentColor"><circle cx="5" cy="12" r="1.8" /><circle cx="12" cy="12" r="1.8" /><circle cx="19" cy="12" r="1.8" /></svg>
        </button>
      </slot>
    </DropdownMenuTrigger>

    <DropdownMenuPortal>
      <DropdownMenuContent
        class="z-50 min-w-[220px] p-1.5 bg-menu rounded-[10px] shadow-menu border border-line-3 text-[13px] animate-fade focus:outline-none"
        :side-offset="4"
        :align="align"
        :collision-padding="4"
        @close-auto-focus="onCloseAutoFocus"
      >
        <template v-for="(option, index) in getOpts" :key="index">
          <DropdownMenuSeparator v-if="option.separator" class="h-px bg-line-2 my-1.5 mx-1" />
          <DropdownMenuItem
            v-else
            class="w-full px-2.5 py-[7px] rounded-md text-left cursor-pointer flex items-center gap-2 outline-none data-highlighted:bg-hover data-disabled:opacity-45 data-disabled:cursor-not-allowed"
            :class="{ 'text-danger-fg': option.danger }"
            :disabled="loadingIndex !== null || option.disabled"
            @select="onSelect($event, index, option.callback)"
          >
            <app-spinner v-if="loadingIndex === index" class="size-4 animate-spin" />
            <component :is="option.icon" v-else-if="option.icon" class="size-4" />
            {{ option.label }}
          </DropdownMenuItem>
        </template>
      </DropdownMenuContent>
    </DropdownMenuPortal>
  </DropdownMenuRoot>
</template>

<script lang="ts" setup>
import type { FunctionalComponent, SVGAttributes } from 'vue'

export interface AppOption {
  icon?: FunctionalComponent<SVGAttributes>
  label: string
  callback?: () => void | Promise<void>
  hide?: boolean
  danger?: boolean
  disabled?: boolean
  /** Renders a divider instead of an item. */
  separator?: boolean
}

// Props
const props = withDefaults(defineProps<{
  options: AppOption[]
  /** Accessible name of the default trigger. */
  label?: string
  align?: 'start' | 'center' | 'end'
}>(), {
  align: 'end',
})

// Reactive state
const isOpen = ref(false)
const loadingIndex = ref<number | null>(null)

// Computed
const getOpts = computed(() => props.options.filter(opt => !opt.hide))

// Functions
function open() {
  isOpen.value = true
}

function close() {
  isOpen.value = false
}

function toggle() {
  isOpen.value = !isOpen.value
}

// Don't pull focus back to the trigger if an option just opened a dialog
function onCloseAutoFocus(event: Event) {
  if (document.querySelector('[role="dialog"][data-state="open"]')) {
    event.preventDefault()
  }
}

async function onSelect(event: Event, index: number, callback?: () => void | Promise<void>) {
  const result = callback?.()
  if (!(result instanceof Promise)) {
    return
  }

  // Keep the menu open with a spinner while the async callback runs
  event.preventDefault()
  loadingIndex.value = index
  try {
    await result
  }
  finally {
    loadingIndex.value = null
    close()
  }
}

defineExpose({
  open,
  close,
  toggle,
})
</script>
