<template>
  <transition name="float-panel">
    <div
      v-if="draft.isEditing"
      data-floating-bar
      role="status"
      class="sticky bottom-4 z-30 mx-auto mt-4 w-[min(660px,100%)] box-border flex flex-wrap items-center gap-2 py-2.5 pr-2.5 pl-4 bg-menu border border-line-3 rounded-[14px] shadow-bar"
    >
      <span aria-hidden="true" class="size-2 rounded-full bg-focus" />
      <span class="flex-1 min-w-40">
        <strong class="font-semibold">{{ $t('editBar.unsaved', draft.changeCount) }}</strong>
        <span class="text-[13px] text-muted-2"> · {{ $t('editBar.notApplied') }}</span>
      </span>
      <app-button
        variant="secondary"
        icon
        :disabled="!draft.canUndo"
        :aria-label="$t('editBar.undoLabel', { shortcut: formatShortcut('z') })"
        :title="$t('editBar.undoTitle', { shortcut: formatShortcut('z') })"
        @click="draft.undo()"
      >
        <svg aria-hidden="true" width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M9 14 4 9l5-5" /><path d="M4 9h11a5 5 0 0 1 0 10h-3" /></svg>
      </app-button>
      <app-button
        variant="secondary"
        icon
        :disabled="!draft.canRedo"
        :aria-label="$t('editBar.redoLabel', { shortcut: formatShortcut('z', { mod: true, shift: true }) })"
        :title="$t('editBar.redoTitle', { shortcut: formatShortcut('z', { mod: true, shift: true }) })"
        @click="draft.redo()"
      >
        <svg aria-hidden="true" width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="m15 14 5-5-5-5" /><path d="M20 9H9a5 5 0 0 0 0 10h3" /></svg>
      </app-button>
      <app-button variant="secondary" class="!rounded-lg !py-2" @click="draft.discard()">
        {{ $t('editBar.discard') }}
      </app-button>
      <app-button class="!rounded-lg !py-2 !pl-4 !pr-3" :loading="draft.isSaving" @click="draft.save().catch(() => {})">
        {{ $t('editBar.save') }}
        <kbd class="font-mono text-[11px] font-medium px-[5px] py-px rounded bg-white/18">{{ formatShortcut('s') }}</kbd>
      </app-button>
    </div>
  </transition>
</template>

<script lang="ts" setup>
const draft = useDraftStore()
</script>

<style scoped>
.float-panel-enter-active,
.float-panel-leave-active {
  transition:
    transform 200ms ease,
    opacity 200ms ease;
}

.float-panel-enter-from,
.float-panel-leave-to {
  transform: translateY(16px);
  opacity: 0;
}
</style>
