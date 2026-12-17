<template>
  <label :for="uid" class="flex flex-col gap-1.5 text-[13px] text-fg-2" :class="attrs.class as any">
    <span
      v-if="label || $slots.label"
      :class="{ 'sr-only': srOnlyLabel }"
    >
      <slot name="label">{{ label }}</slot>
    </span>
    <span class="flex gap-2">
      <input
        :id="uid"
        v-bind="inputAttrs"
        v-model="modelValue"
        class="flex-1 min-w-0 bg-bg border border-field rounded-lg px-2.5 py-2 text-sm text-fg outline-none placeholder:text-faint focus:border-accent disabled:opacity-60"
        :class="{ 'font-mono text-[13px]': mono }"
      >
      <slot name="trailing" />
    </span>
  </label>
</template>

<script lang="ts" setup>
defineOptions({
  inheritAttrs: false,
})

// Props
defineProps<{
  label?: string
  srOnlyLabel?: boolean
  /** Monospace text, for paths and file names. */
  mono?: boolean
}>()

// V-Model(s)
const modelValue = defineModel<any>()

// Non-reactive state
const uid = useId()
const attrs = useAttrs()

const inputAttrs = computed(() => {
  const { class: _class, ...rest } = attrs
  // No autocorrect by default: it rewrites mod and profile names when the field loses focus
  return {
    autocorrect: 'off',
    autocapitalize: 'off',
    spellcheck: false,
    ...rest,
  }
})
</script>
