<template>
  <DropdownMenuRoot v-model:open="isOpen">
    <DropdownMenuTrigger as-child>
      <app-button variant="secondary" class="cursor-pointer flex items-center justify-center">
        <span class="sr-only">
          Toggle dropdown
        </span>

        <IconMiOptionsVertical class="size-6" />
      </app-button>
    </DropdownMenuTrigger>

    <DropdownMenuPortal>
      <DropdownMenuContent
        class="z-50 w-48 bg-gray-800 rounded shadow-lg border-gray-700 border animate-fade focus:outline-none"
        :side-offset="8"
        align="start"
        :collision-padding="4"
        @close-auto-focus="onCloseAutoFocus"
      >
        <DropdownMenuItem
          v-for="(option, index) in getOpts"
          :key="index"
          class="w-full p-2 text-sm text-left cursor-pointer flex items-center gap-2 outline-none data-highlighted:bg-gray-700 data-disabled:opacity-50 data-disabled:cursor-not-allowed"
          :disabled="loadingIndex !== null"
          @select="onSelect($event, index, option.callback)"
        >
          <app-spinner v-if="loadingIndex === index" class="size-4 animate-spin" />
          <component :is="option.icon" v-else-if="option.icon" class="size-4" />
          {{ option.label }}
        </DropdownMenuItem>
      </DropdownMenuContent>
    </DropdownMenuPortal>
  </DropdownMenuRoot>
</template>

<script lang="ts" setup>
import type { FunctionalComponent, SVGAttributes } from 'vue'

// Props
const props = defineProps<{
  options: {
    icon?: FunctionalComponent<SVGAttributes>
    label: string
    callback?: () => void | Promise<void>
    hide?: boolean
  }[]
}>()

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
