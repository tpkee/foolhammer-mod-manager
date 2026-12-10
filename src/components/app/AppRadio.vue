<template>
  <RadioGroupRoot
    v-model="modelValue"
    :disabled="disabled"
    class="flex items-center gap-2.5"
    :class="attrs.class as any"
  >
    <RadioGroupItem
      :id="uid"
      v-bind="itemAttrs"
      :value="value as AcceptableValue"
      class="size-4 shrink-0 flex items-center justify-center rounded-full border border-[#5A6272] bg-bg cursor-pointer data-[state=checked]:border-accent data-[state=checked]:bg-accent disabled:opacity-45 disabled:cursor-not-allowed"
    >
      <RadioGroupIndicator class="size-1.5 rounded-full bg-white" />
    </RadioGroupItem>
    <Label
      v-if="label"
      :for="uid"
      class="cursor-pointer"
      :class="{ 'sr-only': srOnlyLabel }"
    >
      {{ label }}
    </Label>
  </RadioGroupRoot>
</template>

<script lang="ts" setup generic="T">
import type { AcceptableValue } from 'reka-ui'

defineOptions({
  inheritAttrs: false,
})

defineProps<{
  label?: string
  value?: T
  srOnlyLabel?: boolean
  disabled?: boolean
}>()

const modelValue = defineModel<any>()

const uid = useId()
const attrs = useAttrs()

const itemAttrs = computed(() => {
  const { class: _class, ...rest } = attrs
  return rest
})
</script>
