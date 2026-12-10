<template>
  <span
    aria-hidden="true"
    class="shrink-0 grid place-items-center rounded-[7px] text-game-fg text-[11px] font-bold overflow-hidden"
    :class="{ 'bg-game-bg': !image }"
  >
    <img v-if="image" :src="image" alt="" class="size-full object-contain drop-shadow-[0_1px_2px_rgba(0,0,0,.6)]">
    <template v-else>
      {{ short }}
    </template>
  </span>
</template>

<script lang="ts" setup>
const props = defineProps<{
  gameId: Nullable<string>
}>()

const { t, te } = useI18n()

const image = computed(() => props.gameId
  ? useGameImage(props.gameId)
  : null)

const short = computed(() => props.gameId && te(`gamesShort.${props.gameId}`)
  ? t(`gamesShort.${props.gameId}`)
  : '?')
</script>
