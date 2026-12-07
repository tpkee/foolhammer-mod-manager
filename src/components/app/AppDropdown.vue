<template>
  <PopoverRoot v-model:open="isOpen">
    <PopoverAnchor ref="anchor" class="relative inline-block">
      <slot name="trigger" :toggle="toggle" :is-open="isOpen" />
    </PopoverAnchor>

    <PopoverPortal>
      <PopoverContent
        class="z-50 bg-gray-800 rounded shadow-lg border-gray-700 border animate-fade focus:outline-none"
        :side-offset="offset"
        align="start"
        side="bottom"
        :collision-padding="4"
        @interact-outside="onInteractOutside"
      >
        <slot :close="close" />
      </PopoverContent>
    </PopoverPortal>
  </PopoverRoot>
</template>

<script lang="ts" setup>
// Props
const props = withDefaults(defineProps<{
  /** Offset in pixels from the trigger */
  offset?: number
  disabled?: boolean
}>(), {
  offset: 8,
})

// Refs
const anchorRef = useTemplateRef<{ $el: HTMLElement }>('anchor')
const isOpen = ref(false)

// Functions
function toggle() {
  isOpen.value
    ? close()
    : open()
}

function open() {
  if (props.disabled) {
    return
  }
  isOpen.value = true
}

function close() {
  isOpen.value = false
}

// Clicks on the trigger are handled by `toggle`; don't let the outside-dismiss close it first
function onInteractOutside(event: CustomEvent) {
  const target = event.detail?.originalEvent?.target as Node | undefined
  if (target && anchorRef.value?.$el?.contains(target)) {
    event.preventDefault()
  }
}

// Expose for parent components
defineExpose({ open, close, toggle })
</script>
