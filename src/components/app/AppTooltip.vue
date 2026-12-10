<template>
  <TooltipRoot :disabled="disabled" :delay-duration="150">
    <TooltipTrigger as-child>
      <div
        v-bind="attrs"
        class="group/tooltip relative inline-flex"
      >
        <slot />
      </div>
    </TooltipTrigger>

    <TooltipPortal>
      <TooltipContent
        class="z-50 w-fit max-w-80 px-2 py-[5px] bg-fg text-bg rounded-md text-xs font-medium animate-fade"
        :side="side"
        align="center"
        :side-offset="6"
        :collision-padding="4"
      >
        <slot name="content" />
      </TooltipContent>
    </TooltipPortal>
  </TooltipRoot>
</template>

<script lang="ts" setup>
defineOptions({
  inheritAttrs: false,
})

withDefaults(defineProps<{
  disabled?: boolean
  side?: 'top' | 'right' | 'bottom' | 'left'
}>(), {
  side: 'top',
})

const attrs = useAttrs()
</script>
