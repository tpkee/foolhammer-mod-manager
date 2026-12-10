<template>
  <app-modal v-model:open="open" title="New profile">
    <form id="new-profile" class="flex flex-col gap-3.5" @submit.prevent="submit">
      <div class="flex flex-col gap-1.5">
        <app-input v-model="name" label="Name" @input="touched = true" />
        <p v-if="error" class="m-0 text-[13px] text-danger-fg">
          {{ error }}
        </p>
      </div>

      <fieldset class="border-0 m-0 p-0 flex flex-col gap-1.5">
        <legend class="text-[13px] text-fg-2 mb-1.5 p-0">
          Start from
        </legend>
        <label
          v-for="option in copyOptions"
          :key="option.id ?? 'empty'"
          class="flex items-center gap-2.5 px-2.5 py-2 border border-line-2 rounded-lg cursor-pointer"
        >
          <input v-model="copyFrom" type="radio" name="copy-from" :value="option.id" class="size-4 m-0">
          <span class="flex-1">{{ option.label }}</span>
          <span class="text-xs text-muted-2">{{ option.meta }}</span>
        </label>
      </fieldset>

      <app-checkbox v-model="makeDefault" label="Open this profile on start" class="text-[13px]" />
    </form>

    <template #footer>
      <app-button variant="secondary" @click="open = false">
        Cancel
      </app-button>
      <app-button type="submit" form="new-profile" :disabled="!!nameError" :loading="isLoading">
        Create profile
      </app-button>
    </template>
  </app-modal>
</template>

<script lang="ts" setup>
const open = defineModel<boolean>('open', { required: true })

const gameStore = useGameStore()
const { createProfile } = useProfileActions()
const { toast } = useToast()

const name = ref('')
const touched = ref(false)
const copyFrom = ref<Nullable<string>>(null)
const makeDefault = ref(false)
const isLoading = ref(false)

const nameError = computed(() => profileNameError(name.value, gameStore.getProfiles))
const error = computed(() => touched.value || name.value
  ? nameError.value
  : '')

const copyOptions = computed(() => [
  { id: null, label: 'Empty profile', meta: '' },
  ...gameStore.getProfiles.map(p => ({ id: p.id, label: `Copy of ${p.name}`, meta: `${p.mods.length} mods` })),
])

watch(open, (open) => {
  if (!open)
    return
  name.value = ''
  touched.value = false
  copyFrom.value = null
  makeDefault.value = gameStore.getProfiles.length === 0
})

async function submit() {
  touched.value = true
  if (nameError.value)
    return
  isLoading.value = true
  try {
    await createProfile({
      name: name.value.trim(),
      copyFrom: copyFrom.value,
      makeDefault: makeDefault.value,
    })
    open.value = false
  }
  catch (err) {
    console.error('Failed to create profile:', err)
    toast('Couldn’t create the profile')
  }
  finally {
    isLoading.value = false
  }
}
</script>
