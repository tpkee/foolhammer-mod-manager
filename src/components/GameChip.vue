<template>
  <span
    aria-hidden="true"
    class="shrink-0 grid place-items-center rounded-[7px] bg-game-bg text-game-fg text-[11px] font-bold overflow-hidden"
  >
    {{ short }}
  </span>
</template>

<script lang="ts" setup>
const props = defineProps<{
  gameId: Nullable<string>
}>()

const { t, te } = useI18n()

const short = computed(() => props.gameId && te(`gamesShort.${props.gameId}`)
  ? t(`gamesShort.${props.gameId}`)
  : '?')
</script>
