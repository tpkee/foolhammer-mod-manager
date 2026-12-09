<template>
  <div class="flex items-center gap-2.5" :class="attrs.class as any">
    <CheckboxRoot
      :id="uid"
      v-bind="rootAttrs"
      :model-value="isChecked"
      class="size-4 shrink-0 flex items-center justify-center rounded-[4px] border border-[#5A6272] bg-bg cursor-pointer data-[state=checked]:bg-accent data-[state=checked]:border-accent data-[state=indeterminate]:bg-accent data-[state=indeterminate]:border-accent disabled:opacity-45 disabled:cursor-not-allowed"
      @update:model-value="onCheckedChange"
    >
      <CheckboxIndicator>
        <IconMiCheck class="size-3.5 text-white" />
      </CheckboxIndicator>
    </CheckboxRoot>

    <Label
      v-if="label || $slots.label"
      :for="uid"
      class="cursor-pointer"
      :class="{ 'sr-only': srOnlyLabel, 'flex-1 flex items-center gap-2 min-w-0': $slots.label }"
    >
      <slot name="label">
        {{ label }}
      </slot>
    </Label>
  </div>
</template>

<script lang="ts" setup generic="T extends AcceptableValue | boolean">
import type { AcceptableValue } from 'reka-ui'

defineOptions({
  inheritAttrs: false,
})

// Props
const props = defineProps<{
  label?: string
  srOnlyLabel?: boolean
  /** When v-model is an array, this value is added/removed from it */
  value?: T
}>()

// V-Model(s)
const modelValue = defineModel<T | T[] | Set<T>>()

// Non-reactive state
const uid = useId()
const attrs = useAttrs()

// Computed
const rootAttrs = computed(() => {
  const { class: _class, ...rest } = attrs
  return rest
})

const isChecked = computed(() => {
  const model = modelValue.value

  if (model instanceof Set) {
    return model.has(props.value!)
  }

  return Array.isArray(model)
    ? model.includes(props.value!)
    : !!model
})

// Functions
function onCheckedChange(checked: boolean | 'indeterminate') {
  const model = modelValue.value
  const isOn = checked === true

  if (model instanceof Set) {
    const next = new Set(model)
    isOn
      ? next.add(props.value!)
      : next.delete(props.value!)
    modelValue.value = next
    return
  }

  if (Array.isArray(model)) {
    modelValue.value = isOn
      ? [...model, props.value!]
      : model.filter(v => v !== props.value)
    return
  }

  modelValue.value = isOn as T
}
</script>
