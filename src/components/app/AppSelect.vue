<template>
  <div :class="attrs.class as any">
    <Label
      v-if="label"
      :for="uid"
      :class="{ 'sr-only': srOnlyLabel }"
      class="block mb-0.5"
    >
      {{ label }}
    </Label>
    <SelectRoot v-model="modelValue" :disabled="disabled">
      <SelectTrigger
        :id="uid"
        v-bind="triggerAttrs"
        class="inline-flex items-center justify-between gap-1.5 px-1.5 py-1 bg-gray-800 border border-gray-700 focus:outline-none focus:border-purple-600 hover:border-purple-600 data-[state=open]:border-purple-600 transition-all duration-300 rounded cursor-pointer data-disabled:opacity-75 data-disabled:cursor-not-allowed"
      >
        <SelectValue :placeholder="placeholder" />
        <IconMiCaretDown class="size-4 shrink-0" />
      </SelectTrigger>

      <SelectPortal>
        <SelectContent
          position="popper"
          :side-offset="4"
          :collision-padding="4"
          class="z-50 min-w-(--reka-select-trigger-width) max-h-(--reka-select-content-available-height) bg-gray-800 rounded shadow-lg border border-gray-700 animate-fade"
        >
          <SelectViewport class="p-1">
            <SelectItem
              v-for="option in options"
              :key="option.value"
              :value="option.value"
              :disabled="option.disabled"
              class="relative flex items-center gap-1.5 pl-6 pr-2 py-1 text-sm rounded cursor-pointer outline-none select-none data-highlighted:bg-gray-700 data-disabled:opacity-50 data-disabled:cursor-not-allowed"
            >
              <SelectItemIndicator class="absolute left-1 inline-flex items-center">
                <IconMiCheck class="size-4" />
              </SelectItemIndicator>
              <SelectItemText>{{ option.label }}</SelectItemText>
            </SelectItem>
          </SelectViewport>
        </SelectContent>
      </SelectPortal>
    </SelectRoot>
  </div>
</template>

<script lang="ts" setup>
defineOptions({
  inheritAttrs: false,
})

// Props
defineProps<{
  label?: string
  srOnlyLabel?: boolean
  placeholder?: string
  disabled?: boolean
  options: Array<{
    value: string | number
    label: string
    disabled?: boolean
  }>
}>()

// V-Model(s)
const modelValue = defineModel<string | number>()

// Non-reactive state
const uid = useId()
const attrs = useAttrs()

const triggerAttrs = computed(() => {
  const { class: _class, ...rest } = attrs
  return rest
})
</script>
