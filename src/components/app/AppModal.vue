<template>
  <DialogRoot v-model:open="isOpen">
    <DialogPortal>
      <DialogOverlay class="fixed inset-0 z-50 bg-black/50 animate-fade" />

      <div class="fixed inset-0 z-50 flex items-center justify-center pointer-events-none">
        <DialogContent
          class="relative pointer-events-auto bg-gray-800 rounded shadow-lg max-h-[90vh] overflow-y-auto w-[90vw] animate-pop focus:outline-none"
          :aria-describedby="undefined"
          @pointer-down-outside="onOutside"
          @interact-outside="onOutside"
        >
          <slot :close="close" />
        </DialogContent>
      </div>
    </DialogPortal>
  </DialogRoot>
</template>

<script lang="ts" setup>
const props = withDefaults(
  defineProps<{
    closeOnBackdrop?: boolean
  }>(),
  {
    closeOnBackdrop: true,
  },
)

const isOpen = ref(false)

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
