<template>
  <app-modal v-model:open="open" :title="$t('profiles.new')">
    <form id="new-profile" class="flex flex-col gap-3.5" @submit.prevent="submit">
      <div class="flex flex-col gap-1.5">
        <app-input v-model="name" :label="$t('common.name')" @input="touched = true" />
        <p v-if="error" class="m-0 text-[13px] text-danger-fg">
          {{ error }}
        </p>
      </div>

      <fieldset class="border-0 m-0 p-0 flex flex-col gap-1.5">
        <legend class="text-[13px] text-fg-2 mb-1.5 p-0">
          {{ $t('dialogs.newProfile.startFrom') }}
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

      <app-checkbox v-model="makeDefault" :label="$t('profileSwitcher.setDefault')" class="text-[13px]" />
    </form>

    <template #footer>
      <app-button variant="secondary" @click="open = false">
        {{ $t('common.cancel') }}
      </app-button>
      <app-button type="submit" form="new-profile" :disabled="!!nameError" :loading="isLoading">
        {{ $t('dialogs.newProfile.submit') }}
      </app-button>
    </template>
  </app-modal>
</template>

<script lang="ts" setup>
const open = defineModel<boolean>('open', { required: true })

const { t } = useI18n()
const currentGame = useCurrentGameStore()
const { createProfile } = useProfileActions()
const { toast } = useToastStore()

const name = ref('')
const touched = ref(false)
const copyFrom = ref<Nullable<string>>(null)
const makeDefault = ref(false)
const isLoading = ref(false)

const nameError = computed(() => {
  const key = profileNameError(name.value, currentGame.profiles)
  return key
    ? t(key)
    : ''
})
const error = computed(() => touched.value || name.value
  ? nameError.value
  : '')

const copyOptions = computed(() => [
  {
    id: null,
    label: t('dialogs.newProfile.empty'),
    meta: '',
  },
  ...currentGame.profiles.map(p => ({
    id: p.id,
    label: t('dialogs.newProfile.copyOf', { name: p.name }),
    meta: t('mods.modCount', p.mods.length),
  })),
])

watch(open, (open) => {
  if (!open)
    return
  name.value = ''
  touched.value = false
  copyFrom.value = null
  makeDefault.value = currentGame.profiles.length === 0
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
    toast(t('dialogs.newProfile.error'))
  }
  finally {
    isLoading.value = false
  }
}
</script>
