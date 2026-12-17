<template>
  <div class="p-6 flex flex-col gap-4">
    <div class="flex flex-wrap items-end justify-between gap-4">
      <div>
        <h1 class="m-0 text-[22px] font-semibold tracking-[-0.01em]">
          {{ $t('profiles.title') }}
        </h1>
        <p class="mt-1 text-muted max-w-[620px]">
          {{ $t('profiles.subtitle') }}
        </p>
      </div>
      <app-button @click="creating = true">
        <svg aria-hidden="true" width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.2" stroke-linecap="round"><path d="M12 5v14M5 12h14" /></svg>
        {{ $t('profiles.new') }}
      </app-button>
    </div>

    <table-profiles @create="creating = true" />

    <mods-edit-bar />

    <dialog-new-profile v-model:open="creating" />
  </div>
</template>

<script setup lang="ts">
const creating = ref(false)
</script>
