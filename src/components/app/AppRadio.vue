<template>
  <RadioGroupRoot
    v-model="modelValue"
    :disabled="disabled"
    class="flex items-center gap-1.5"
    :class="attrs.class as any"
  >
    <RadioGroupItem
      :id="uid"
      v-bind="itemAttrs"
      :value="value as AcceptableValue"
      class="size-4 shrink-0 flex items-center justify-center rounded-full border border-gray-700 bg-gray-800 cursor-pointer data-[state=checked]:border-purple-600 disabled:opacity-50 disabled:cursor-not-allowed focus-visible:outline focus-visible:outline-purple-500"
    >
      <RadioGroupIndicator class="size-2 rounded-full bg-purple-600" />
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
