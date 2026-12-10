<template>
  <DialogRoot v-model:open="isOpen">
    <DialogPortal>
      <DialogOverlay class="fixed inset-0 z-50 bg-[rgba(4,5,8,.65)] animate-fade" />

      <div class="fixed inset-0 z-50 flex items-start justify-center pt-[120px] px-5 pb-5 pointer-events-none">
        <DialogContent
          class="relative pointer-events-auto flex flex-col bg-panel border border-line-3 rounded-2xl shadow-dialog max-h-[calc(100vh-140px)] overflow-y-auto animate-pop focus:outline-none"
          :class="[padded ? 'p-[22px] gap-3.5' : '', contentClass]"
          :style="{ width: `min(${width}px, 100%)` }"
          v-bind="description || slottedDescription ? {} : { 'aria-describedby': undefined }"
          @pointer-down-outside="onOutside"
          @interact-outside="onOutside"
          @close-auto-focus="emit('closeAutoFocus', $event)"
        >
          <DialogTitle v-if="title" class="m-0 text-lg font-semibold">
            {{ title }}
          </DialogTitle>
          <DialogDescription v-if="description" class="m-0 text-[13px] text-muted">
            {{ description }}
          </DialogDescription>

          <slot :close="close" />

          <div v-if="$slots.footer" class="flex flex-wrap gap-2.5 justify-end mt-1">
            <slot name="footer" :close="close" />
          </div>
        </DialogContent>
      </div>
    </DialogPortal>
  </DialogRoot>
</template>

<script lang="ts" setup>
const props = withDefaults(
  defineProps<{
    title?: string
    description?: string
    /** Max width in px. */
    width?: number
    /** Default 22px padding; turn off for dialogs with their own sections. */
    padded?: boolean
    closeOnBackdrop?: boolean
    /** Extra classes for the dialog panel. */
    contentClass?: string
    /** Set when the slot renders its own DialogDescription, so it stays linked for screen readers. */
    slottedDescription?: boolean
  }>(),
  {
    width: 460,
    padded: true,
    closeOnBackdrop: true,
  },
)

const emit = defineEmits<{
  close: []
  closeAutoFocus: [event: Event]
}>()

/** Optional: bind `v-model:open` instead of calling `open()` / `close()`. */
const isOpen = defineModel<boolean>('open', { default: false })

watch(isOpen, (value) => {
  if (!value)
    emit('close')
})

function open() {
  isOpen.value = true
}

function close() {
  isOpen.value = false
}

function onOutside(event: Event) {
  if (!props.closeOnBackdrop) {
    event.preventDefault()
  }
}

defineExpose({ open, close })
</script>
