<template>
  <button
    type="button"
    class="relative inline-flex items-center justify-center gap-2 transition-[filter,background-color] disabled:opacity-45 disabled:cursor-not-allowed"
    :class="[variantClasses, sizeClasses]"
    :disabled="disabled || loading"
  >
    <app-spinner v-if="loading" class="size-4 animate-spin" />
    <slot />
  </button>
</template>

<script lang="ts" setup>
type ButtonVariant = 'primary' | 'secondary' | 'danger' | 'ghost'
type ButtonSize = 'sm' | 'md'

const props = withDefaults(
  defineProps<{
    variant?: ButtonVariant
    size?: ButtonSize
    /** Square button holding a single icon. */
    icon?: boolean
    disabled?: boolean
    loading?: boolean
  }>(),
  {
    variant: 'primary',
    size: 'md',
  },
)

const variantClasses = computed(() => {
  const variants: Record<ButtonVariant, string> = {
    primary: 'border-0 bg-accent text-white font-semibold hover:enabled:brightness-112',
    secondary: 'border border-line-3 bg-transparent hover:enabled:bg-hover',
    danger: 'border border-danger-line bg-transparent text-danger-fg hover:enabled:bg-hover',
    ghost: 'border-0 bg-transparent hover:enabled:bg-hover',
  }
  return variants[props.variant]
})

const sizeClasses = computed(() => {
  if (props.icon) {
    return props.size === 'sm'
      ? 'size-8 rounded-lg'
      : 'size-9 rounded-lg'
  }
  return props.size === 'sm'
    ? 'px-3 py-[7px] rounded-lg text-[13px]'
    : 'px-3.5 py-[9px] rounded-[10px]'
})
</script>
