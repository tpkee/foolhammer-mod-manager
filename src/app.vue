<template>
  <TooltipProvider>
    <NuxtLoadingIndicator color="#7C3AED" />
    <NuxtRouteAnnouncer />
    <div v-if="showSetup" class="flex min-h-screen bg-bg text-fg">
      <setup-wizard />
    </div>
    <NuxtLayout v-else>
      <NuxtPage />
    </NuxtLayout>

    <app-toast :messages="toasts.messages" @dismiss="toasts.dismiss" />
  </TooltipProvider>
</template>

<script setup lang="ts">
const toasts = useToastStore()
const { locale } = useI18n()

const settingsQuery = useSettings()
// The first screen depends on the settings: wait for them
await settingsQuery.suspense().catch(() => {})
const settings = settingsQuery.data

// Only on first run, until setup is completed
const showSetup = computed(() => settings.value?.setupCompleted === false)

useHeadSafe({
  htmlAttrs: {
    lang: locale.value,
  },
})
</script>
