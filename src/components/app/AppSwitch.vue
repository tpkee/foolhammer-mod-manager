<template>
  <div class="flex items-center gap-2.5">
    <SwitchRoot
      :id="uid"
      v-model="modelValue"
      :disabled="disabled"
      class="w-8.5 h-5 flex shrink-0 rounded-full relative transition-[background] data-[state=unchecked]:bg-line-3 data-[state=checked]:bg-accent disabled:opacity-45"
    >
      <SwitchThumb
        class="size-4 my-auto bg-white rounded-full shadow-xl transition-transform translate-x-0.5 will-change-transform data-[state=checked]:translate-x-full"
      />
    </SwitchRoot>
    <label :for="uid" class="text-[13px] text-fg-2 select-none">
      <slot>{{ label }}</slot>
    </label>
  </div>
</template>

<script lang="ts" setup>
defineProps<{
  label?: string
  disabled?: boolean
}>()

const modelValue = defineModel<boolean>({ default: false })

const uid = useId()
</script>
