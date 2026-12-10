<template>
  <div :class="attrs.class as any">
    <Label
      v-if="label"
      :for="uid"
      :class="{ 'sr-only': srOnlyLabel }"
      class="block mb-1.5 text-[13px] text-fg-2"
    >
      {{ label }}
    </Label>
    <SelectRoot v-model="modelValue" :disabled="disabled">
      <SelectTrigger
        :id="uid"
        v-bind="triggerAttrs"
        class="w-full min-w-0 inline-flex items-center justify-between gap-1 px-2 py-1 bg-bg border border-field rounded-[7px] text-xs text-fg-2 outline-none focus:border-accent data-[state=open]:border-accent cursor-pointer data-disabled:opacity-60 data-disabled:cursor-not-allowed"
      >
        <SelectValue :placeholder="placeholder" />
        <IconMiChevronDown class="size-3 shrink-0" />
      </SelectTrigger>

      <SelectPortal>
        <SelectContent
          position="popper"
          :side-offset="4"
          :collision-padding="4"
          class="z-50 min-w-(--reka-select-trigger-width) max-h-(--reka-select-content-available-height) bg-menu rounded-[10px] shadow-menu border border-line-3 animate-fade"
        >
          <SelectViewport class="p-1.5">
            <SelectItem
              v-for="option in options"
              :key="option.value"
              :value="option.value"
              :disabled="option.disabled"
              class="relative flex items-center gap-1.5 pl-6 pr-2.5 py-[7px] text-[13px] rounded-md cursor-pointer outline-none select-none data-highlighted:bg-hover data-disabled:opacity-50 data-disabled:cursor-not-allowed"
            >
              <SelectItemIndicator class="absolute left-1 inline-flex items-center">
                <IconMiCheck class="size-3.5 text-accent-fg" />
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
