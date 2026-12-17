<template>
  <div class="flex min-h-screen bg-bg text-fg">
    <side-nav :games="supportedGames" />

    <main class="flex-1 min-w-0 flex flex-col">
      <top-bar />
      <slot />
    </main>

    <tour-guide />
  </div>
</template>

<script setup lang="ts">
const draft = useDraftStore()

const { data } = useSupportedGames()
const supportedGames = computed(() => data.value ?? [])

// Draft shortcuts: Ctrl/Cmd + Z, Ctrl/Cmd + Shift + Z, Ctrl/Cmd + S
onKeyStroke((event) => {
  if (!(event.ctrlKey || event.metaKey) || event.altKey)
    return
  const key = event.key.toLowerCase()
  const inField = event.target instanceof HTMLInputElement || event.target instanceof HTMLTextAreaElement

  if (key === 's') {
    event.preventDefault()
    draft.save().catch(() => {})
  }
  else if (key === 'z' && !inField) {
    event.preventDefault()
    event.shiftKey
      ? draft.redo()
      : draft.undo()
  }
})
</script>
