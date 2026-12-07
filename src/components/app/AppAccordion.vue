<template>
  <CollapsibleRoot v-model:open="isOpen" :disabled="disabled" class="relative">
    <div
      class="w-full flex items-center justify-between gap-2 px-2 py-1.5 text-left border border-gray-700 rounded"
      :class="{ 'opacity-60 cursor-not-allowed': disabled, 'rounded-b-none border-b-transparent': isOpen }"
    >
      <app-checkbox
        v-if="checked != null"
        v-model="checked"
        :label="title"
        sr-only-label
      />
      <CollapsibleTrigger
        class="flex items-center justify-between gap-2 w-full cursor-pointer disabled:cursor-not-allowed"
      >
        <span class="text-sm font-medium">
          {{ title }}
        </span>
        <IconMiCaretDown class="size-4 transition-transform" :class="{ 'rotate-180': isOpen }" />
      </CollapsibleTrigger>
    </div>

    <CollapsibleContent
      class="overflow-hidden animate-collapsible w-full border rounded-b border-gray-700 -mt-px"
    >
      <div class="px-2 pb-2 pt-2.5">
        <slot />
      </div>
    </CollapsibleContent>
  </CollapsibleRoot>
</template>

<script lang="ts" setup>
const props = defineProps<{
  disabled?: boolean
  title: string
}>()
const checked = defineModel({
  type: Boolean,
  required: false,
  default: undefined,
})

const isOpen = ref(false)

function open() {
  if (props.disabled) {
    return
  }
  isOpen.value = true
}

function close() {
  isOpen.value = false
}

function toggle() {
  isOpen.value
    ? close()
    : open()
}

defineExpose({ open, close, toggle })
</script>
