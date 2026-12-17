<template>
  <ToastProvider :duration="2200" swipe-direction="right">
    <ToastRoot
      v-for="message in messages"
      :key="message.id"
      class="px-4 py-2.5 bg-fg text-bg rounded-[10px] font-medium shadow-bar animate-fade"
      @update:open="(open: boolean) => !open && emit('dismiss', message.id)"
    >
      <ToastDescription>{{ message.text }}</ToastDescription>
    </ToastRoot>

    <ToastViewport class="toast-viewport fixed bottom-5 right-5 z-[90] flex flex-col items-end gap-2 outline-none transition-[bottom] duration-200" />
  </ToastProvider>
</template>

<script lang="ts" setup>
defineProps<{
  messages: { id: number, text: string }[]
}>()
const emit = defineEmits<{
  dismiss: [id: number]
}>()
</script>

<style>
/* Clears the floating bar of the page (the Mods edit bar) while it shows */
body:has([data-floating-bar]) .toast-viewport {
  bottom: 88px;
}
</style>
