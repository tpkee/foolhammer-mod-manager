<template>
  <ToastProvider :duration="2200" swipe-direction="up">
    <ToastRoot
      v-for="message in messages"
      :key="message.id"
      class="px-4 py-2.5 bg-fg text-bg rounded-[10px] font-medium shadow-bar animate-fade"
      @update:open="(open: boolean) => !open && dismiss(message.id)"
    >
      <ToastDescription>{{ message.text }}</ToastDescription>
    </ToastRoot>

    <ToastViewport class="fixed top-5 left-1/2 -translate-x-1/2 z-[90] flex flex-col items-center gap-2 outline-none" />
  </ToastProvider>
</template>

<script lang="ts" setup>
const { messages, dismiss } = useToast()
</script>
