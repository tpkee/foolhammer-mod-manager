<template>
  <app-modal
    v-model:open="open"
    :width="1040"
    :padded="false"
    content-class="h-[min(700px,calc(100vh-140px))] !overflow-hidden"
  >
    <div class="px-[22px] pt-5 pb-3.5 flex items-start gap-3 border-b border-line">
      <DialogTitle class="m-0 flex-1 text-lg font-semibold break-words">
        {{ title }}
      </DialogTitle>
      <DialogClose :aria-label="$t('common.close')" class="size-8 shrink-0 rounded-lg grid place-items-center text-muted-2 hover:bg-hover">
        <IconMiClose class="size-4" />
      </DialogClose>
    </div>

    <div class="shrink-0 px-[22px] py-3.5 border-b border-line flex flex-col gap-2.5">
      <fieldset class="border-0 m-0 p-0 flex flex-wrap items-center gap-x-[22px] gap-y-2">
        <legend class="float-left m-0 mr-1 p-0 text-xs font-semibold tracking-[.06em] uppercase text-muted-2 whitespace-nowrap">
          {{ $t('dialogs.export.include') }}
        </legend>
        <span v-for="option in optionList" :key="option.key" :title="option.hint">
          <app-checkbox
            v-model="options[option.key]"
            :label="option.label"
            :disabled="option.disabled"
            class="text-[13px] whitespace-nowrap"
            :class="{ 'opacity-60': option.disabled }"
          />
        </span>
      </fieldset>

      <p v-if="options.packs && localPacks.length" class="m-0 flex gap-2.5 px-3 py-2.5 border border-warn-line bg-warn-soft rounded-[10px] text-xs text-warn-pale">
        <IconMiWarning class="size-4 shrink-0 mt-px text-warn" />
        <span>{{ $t('dialogs.export.packsNotice', { packs: localPacks.join($t('dialogs.export.and')) }) }}</span>
      </p>
    </div>

    <div class="flex-1 min-h-0 px-[22px] py-[18px] flex flex-col gap-2.5">
      <div class="flex items-center gap-2">
        <span class="text-xs font-semibold tracking-[.06em] uppercase text-muted-2">{{ $t('dialogs.export.preview') }}</span>
        <span class="flex-1 min-w-0 truncate text-xs text-muted-2 font-mono">{{ preview?.fileName }}</span>
      </div>

      <div class="relative flex-1 min-h-0 flex">
        <button
          v-if="preview"
          type="button"
          class="absolute top-2 right-2 z-1 flex items-center gap-1.5 px-2.5 py-[5px] border rounded-lg bg-panel text-xs hover:bg-hover"
          :class="copied ? 'text-ok-fg border-ok-line' : 'border-line-3'"
          :aria-label="$t('dialogs.export.copyLabel')"
          @click="copy(preview.contents)"
        >
          <IconMiCheck v-if="copied" class="size-3.5" />
          <IconMiCopy v-else class="size-3.5" />
          {{ copied ? $t('common.copied') : $t('common.copy') }}
        </button>

        <pre
          v-if="preview"
          class="flex-1 min-w-0 min-h-0 m-0 py-3.5 pl-3.5 pr-[92px] overflow-auto bg-bg border border-line rounded-[10px] font-mono text-xs leading-[1.6] text-[#c9ced6] whitespace-pre-wrap break-all"
        >{{ preview.contents }}</pre>
        <p v-else-if="isError" class="flex-1 m-0 grid place-items-center bg-bg border border-line rounded-[10px] text-[13px] text-danger-fg">
          {{ $t('dialogs.export.previewError') }}
        </p>
        <p v-else class="flex-1 m-0 flex items-center justify-center gap-2.5 bg-bg border border-line rounded-[10px] text-[13px] text-muted" role="status">
          <app-spinner class="size-4 animate-spin" />
          {{ $t('dialogs.export.loading') }}
        </p>
      </div>
    </div>

    <div class="px-[22px] py-3.5 border-t border-line flex gap-2.5 justify-end">
      <app-button variant="secondary" @click="open = false">
        {{ $t('common.cancel') }}
      </app-button>
      <app-button :disabled="!preview" :loading="isSaving" @click="saveFile">
        {{ $t('dialogs.export.submit') }}
      </app-button>
    </div>
  </app-modal>
</template>

<script lang="ts" setup>
import type { ExportOptions, ExportPreview, ExportTarget } from '~/types/share'
import { save } from '@tauri-apps/plugin-dialog'

const props = defineProps<{
  /** The profile or group to export. */
  target: Nullable<ExportTarget>
}>()
const open = defineModel<boolean>('open', { required: true })

const { t } = useI18n()
const currentGame = useCurrentGameStore()
const draft = useDraftStore()
const { toast } = useToastStore()
const { mutateAsync: saveExport } = useSaveExport()
const { copy, copied } = useClipboard({ copiedDuring: 1500, legacy: true })

const options = ref<ExportOptions>(defaultOptions())
/** Off while the active profile's unsaved edits are being saved, so the file matches the screen. */
const ready = ref(false)
const isSaving = ref(false)

function defaultOptions(): ExportOptions {
  return {
    order: true,
    disabled: true,
    groups: true,
    names: true,
    packs: false,
  }
}

const profile = computed(() => props.target?.type === 'profile'
  ? currentGame.profiles.find(p => p.id === props.target!.id) ?? null
  : null)
const group = computed(() => props.target?.type === 'group'
  ? currentGame.groups.find(g => g.id === props.target!.id) ?? null
  : null)

const title = computed(() => group.value
  ? t('dialogs.export.titleGroup', { name: group.value.name })
  : t('dialogs.export.titleProfile', { name: profile.value?.name ?? '' }))

const previewTarget = computed(() => open.value && ready.value
  ? props.target
  : null)
const { data, isError } = useExportPreview(previewTarget, options)

// Keeps the last file on screen while a changed option rebuilds it
const preview = ref<Nullable<ExportPreview>>(null)
watch(data, (value) => {
  if (value)
    preview.value = value
})

const localPacks = computed(() => preview.value?.localPacks ?? [])

const optionList = computed(() => {
  const packs = {
    key: 'packs' as const,
    label: t('dialogs.export.options.packs'),
    hint: t('dialogs.export.options.packsHint', localPacks.value.length),
    disabled: !localPacks.value.length,
  }
  const names = {
    key: 'names' as const,
    label: t('dialogs.export.options.names'),
    hint: t('dialogs.export.options.namesHint'),
    disabled: false,
  }
  if (!profile.value)
    return [names, packs]

  const off = profile.value.mods.length - profile.value.enabledCount
  const groupNames = profile.value.groups
    .map(id => currentGame.groups.find(g => g.id === id)?.name)
    .filter(Boolean)
  return [
    {
      key: 'order' as const,
      label: t('dialogs.export.options.order'),
      hint: t('dialogs.export.options.orderHint'),
      disabled: false,
    },
    {
      key: 'disabled' as const,
      label: t('dialogs.export.options.disabled'),
      hint: t('dialogs.export.options.disabledHint', off),
      disabled: false,
    },
    {
      key: 'groups' as const,
      label: t('dialogs.export.options.groups'),
      hint: groupNames.length
        ? groupNames.join(', ')
        : t('dialogs.export.options.groupsNone'),
      disabled: false,
    },
    names,
    packs,
  ]
})

watch(open, async (open) => {
  if (!open)
    return
  options.value = defaultOptions()
  preview.value = null
  ready.value = false
  // The backend exports what's saved: save the active profile's edits first, like Duplicate does
  if (profile.value?.id === currentGame.profileId && draft.isDirty) {
    try {
      await draft.save()
    }
    catch {
      toast(t('dialogs.export.saveFirstError'))
      return
    }
  }
  ready.value = true
})

async function saveFile() {
  const target = props.target
  const file = preview.value
  if (!target || !file)
    return
  const extension = file.fileName.split('.').pop() ?? 'json'
  try {
    const path = await save({
      defaultPath: file.fileName,
      filters: [
        {
          name: t('dialogs.export.fileType', { type: target.type }),
          extensions: [extension],
        },
      ],
    })
    if (!path)
      return
    isSaving.value = true
    await saveExport({
      target,
      options: { ...options.value },
      path,
    })
    open.value = false
    toast(t('dialogs.export.saved', { file: path.split(/[\\/]/).pop() ?? file.fileName }))
  }
  catch (error) {
    console.error('Failed to save the export:', error)
    toast(t('dialogs.export.error'))
  }
  finally {
    isSaving.value = false
  }
}
</script>
