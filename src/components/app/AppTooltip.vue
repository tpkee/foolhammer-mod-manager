<template>
  <TooltipRoot :disabled="disabled" :delay-duration="150">
    <TooltipTrigger as-child>
      <div
        v-bind="attrs"
        class="group/tooltip relative inline-block"
        :class="{
          'underline cursor-pointer': !disabled && !disableUnderline,
        }"
      >
        <slot />
      </div>
    </TooltipTrigger>

    <TooltipPortal>
      <TooltipContent
        class="z-50 w-fit p-2 bg-gray-800 rounded border border-gray-700 shadow animate-fade"
        side="right"
        align="center"
        :side-offset="8"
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

defineProps<{
  disabled?: boolean
  disableUnderline?: boolean
}>()

const attrs = useAttrs()
</script>
