<template>
  <app-modal
    v-model:open="open"
    :width="1040"
    :padded="false"
    content-class="h-[min(700px,calc(100vh-140px))] !overflow-hidden"
  >
    <div class="px-[22px] pt-5 pb-3.5 flex flex-wrap items-center gap-4 border-b border-line">
      <DialogTitle class="m-0 flex-1 text-lg font-semibold">
        {{ title }}
      </DialogTitle>
      <ol class="list-none m-0 p-0 flex gap-1.5 text-[13px]">
        <li
          v-for="(label, index) in steps"
          :key="label"
          class="flex items-center gap-1.5 px-2.5 py-1 rounded-full"
          :class="index === step ? 'bg-accent-bg text-accent-pale' : index < step ? 'text-ok-fg' : 'text-muted-2'"
          :aria-current="index === step ? 'step' : undefined"
        >
          <IconMiCheck v-if="index < step" class="size-3.5" />
          <span v-else class="font-semibold">{{ index + 1 }}</span>
          {{ label }}
        </li>
      </ol>
      <DialogClose :aria-label="$t('common.close')" class="size-8 shrink-0 rounded-lg grid place-items-center text-muted-2 hover:bg-hover">
        <IconMiClose class="size-4" />
      </DialogClose>
    </div>

    <!-- Step 1: source -->
    <div v-if="step === 0" class="flex-1 min-h-0 px-[22px] py-5 flex flex-col gap-3.5">
      <div class="flex-1 min-h-0 flex flex-col gap-2">
        <label :for="textId" class="font-semibold">{{ $t('dialogs.import.paste') }}</label>
        <div class="relative flex-1 min-h-0 flex">
          <button
            v-if="text"
            type="button"
            class="absolute top-2 right-2 z-1 flex items-center gap-1.5 px-2.5 py-[5px] border border-line-3 rounded-lg bg-panel text-xs hover:bg-hover"
            :aria-label="$t('dialogs.import.clearLabel')"
            @click="clear"
          >
            <IconMiClose class="size-3.5" />
            {{ $t('common.clear') }}
          </button>
          <textarea
            :id="textId"
            v-model="text"
            :placeholder="$t('dialogs.import.pastePlaceholder')"
            :aria-invalid="!!readError"
            :aria-describedby="statusId"
            spellcheck="false"
            autocorrect="off"
            autocapitalize="off"
            class="flex-1 min-w-0 min-h-0 resize-none py-3.5 pl-3.5 pr-[92px] bg-bg border rounded-xl font-mono text-xs leading-[1.6] text-[#c9ced6] outline-none placeholder:text-faint focus:border-accent"
            :class="readError ? 'border-[#7f1d1d]' : 'border-field'"
            :style="readError ? { outlineColor: '#7f1d1d' } : undefined"
            @input="file = null"
          />
        </div>
        <p :id="statusId" class="m-0 min-h-[19px] text-[13px]" :class="readError ? 'text-danger-fg' : 'text-muted-2'" role="status">
          <template v-if="readError">
            {{ readError }}
          </template>
          <template v-else-if="isReading">
            {{ $t('dialogs.import.reading') }}
          </template>
        </p>
      </div>

      <div class="flex items-center gap-2.5 text-xs font-semibold tracking-[.06em] text-[#5b6372]" aria-hidden="true">
        <span class="h-px flex-1 bg-line-2" />{{ $t('dialogs.import.or') }}<span class="h-px flex-1 bg-line-2" />
      </div>

      <button
        type="button"
        class="shrink-0 flex flex-wrap items-center gap-4 px-[22px] py-[18px] border-[1.5px] border-dashed rounded-2xl text-left transition-colors hover:border-accent hover:bg-[#16122a]"
        :class="file || dragging ? 'border-accent bg-[#16122a]' : 'border-line-dashed bg-transparent'"
        @click="browse"
      >
        <span aria-hidden="true" class="size-16 rounded-[18px] bg-accent-bg grid place-items-center">
          <svg width="30" height="30" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" class="text-accent-soft"><path d="M14 3H7a2 2 0 0 0-2 2v14a2 2 0 0 0 2 2h10a2 2 0 0 0 2-2V8z" /><path d="M14 3v5h5M12 18v-6M9 15l3-3 3 3" /></svg>
        </span>
        <span class="flex-1 min-w-[200px]">
          <span class="block text-base font-semibold break-all">{{ dragging ? $t('dialogs.import.dropHere') : file ? fileName : $t('dialogs.import.dropTitle') }}</span>
          <span class="block mt-1 text-[13px] text-muted">{{ file ? $t('dialogs.import.dropLoaded') : $t('dialogs.import.dropHint') }}</span>
          <i18n-t keypath="dialogs.import.accepts" tag="span" class="block mt-1.5 text-xs text-muted" scope="global">
            <template #json>
              <span class="font-mono text-fg-2">.json</span>
            </template>
            <template #zip>
              <span class="font-mono text-fg-2">.zip</span>
            </template>
          </i18n-t>
        </span>
        <span class="shrink-0 px-4 py-[9px] border border-line-3 rounded-[10px] bg-chip-2 font-medium">{{ $t('common.browse') }}</span>
      </button>
    </div>

    <!-- Step 2: review -->
    <div v-else-if="preview" class="flex-1 min-h-0 px-[22px] py-5 flex flex-col gap-3.5">
      <div class="flex flex-wrap items-end gap-4">
        <app-input
          v-model="name"
          :label="isGroup ? $t('dialogs.import.groupName') : $t('dialogs.import.profileName')"
          class="flex-[1_1_300px] max-w-[420px] [&_input]:text-[15px] [&_input]:font-semibold"
        />
        <div class="flex flex-wrap gap-2">
          <span
            v-for="chip in summary"
            :key="chip.key"
            class="flex items-center gap-1.5 px-3 py-1.5 rounded-full text-[13px]"
            :class="chip.class"
          >
            <strong>{{ chip.count }}</strong>{{ chip.label }}
          </span>
        </div>
      </div>

      <p v-if="nameError" class="-mt-1.5 m-0 text-[13px] text-danger-fg">
        {{ nameError }}
      </p>

      <div
        v-if="groupTaken"
        role="radiogroup"
        :aria-label="$t('dialogs.import.conflict.label')"
        class="-mt-1 flex flex-wrap items-center gap-x-[18px] gap-y-2 px-3.5 py-2.5 border border-accent-border bg-[#16122a] rounded-[10px] text-[13px]"
      >
        <span class="text-accent-pale font-medium">{{ $t('dialogs.import.conflict.exists', { name: name.trim() }) }}</span>
        <label class="flex items-center gap-2 cursor-pointer">
          <input v-model="conflict" type="radio" name="import-conflict" value="merge" class="size-4 m-0">
          {{ $t('dialogs.import.conflict.merge') }}
        </label>
        <label class="flex items-center gap-2 cursor-pointer">
          <input v-model="conflict" type="radio" name="import-conflict" value="rename" class="size-4 m-0">
          {{ $t('dialogs.import.conflict.rename', { name: altName }) }}
        </label>
      </div>

      <div class="flex-1 min-h-0 overflow-y-auto rounded-xl">
        <app-table :data="rows" :get-row-id="row => String(row.n)" class="[&_table]:min-w-0">
          <app-table-column id="n" header="#" width="52px" cell-class="text-[13px] text-muted-2 tabular-nums">
            <template #default="{ row }: { row: ImportRow }">
              {{ row.n }}
            </template>
          </app-table-column>

          <app-table-column id="mod" :header="$t('dialogs.import.columns.mod')">
            <template #default="{ row }: { row: ImportRow }">
              <span class="block truncate" :class="{ 'text-muted-2': !row.enabled }">{{ row.title }}</span>
              <span class="block text-xs text-faint font-mono truncate">{{ row.pack }}</span>
            </template>
          </app-table-column>

          <app-table-column id="groups" :header="$t('dialogs.import.columns.groups')" width="150px" cell-class="text-xs text-muted">
            <template #default="{ row }: { row: ImportRow }">
              <span class="block truncate">{{ row.groups.length ? row.groups.join(', ') : '—' }}</span>
            </template>
          </app-table-column>

          <app-table-column id="status" :header="$t('dialogs.import.columns.status')" width="140px">
            <template #default="{ row }: { row: ImportRow }">
              <span
                class="text-xs px-2 py-0.5 rounded-full whitespace-nowrap"
                :class="statusClass[row.status]"
                :title="row.status === 'bundled' ? $t('dialogs.import.bundledHint') : undefined"
              >{{ $t(`dialogs.import.status.${row.status}`) }}</span>
            </template>
          </app-table-column>
        </app-table>
      </div>

      <div v-if="isGroup && currentGame.profiles.length" class="flex flex-wrap items-center gap-2">
        <span class="mr-1 text-[13px] text-fg-2">
          {{ $t('dialogs.import.linkProfiles') }} <span class="text-muted-2">{{ $t('common.optional') }}</span>
        </span>
        <app-checkbox
          v-for="profile in currentGame.profiles"
          :key="profile.id"
          v-model="links"
          :value="profile.id"
          :label="profile.name"
          class="px-3 py-1.5 border rounded-full text-[13px]"
          :class="links.includes(profile.id) ? 'border-accent bg-[#16122a]' : 'border-field'"
        />
      </div>

      <app-checkbox v-model="keepMissing" class="!items-start">
        <template #label>
          <span class="flex-1">
            <span class="block">{{ isGroup ? $t('dialogs.import.keepMissingGroup') : $t('dialogs.import.keepMissingProfile') }}</span>
            <span class="block text-[13px] text-muted-2">{{ $t('dialogs.import.keepMissingHint') }}</span>
          </span>
        </template>
      </app-checkbox>
    </div>

    <div class="px-[22px] py-3.5 border-t border-line flex gap-2.5 justify-end">
      <app-button variant="secondary" @click="back">
        {{ step === 0 ? $t('common.cancel') : $t('common.back') }}
      </app-button>
      <app-button v-if="step === 0" :disabled="!preview" @click="toReview">
        {{ $t('common.continue') }}
      </app-button>
      <app-button v-else :disabled="!canSubmit" :loading="isImporting" @click="submit">
        {{ submitLabel }}
      </app-button>
    </div>
  </app-modal>

  <dialog-switch-profile v-model:target="pendingSwitch" />
</template>

<script lang="ts" setup>
import type { GroupConflict, ImportModStatus, ImportSource } from '~/types/share'
import { getCurrentWebview } from '@tauri-apps/api/webview'
import { open as openDialog } from '@tauri-apps/plugin-dialog'

interface ImportRow {
  n: number
  title: string
  pack: string
  enabled: boolean
  groups: string[]
  status: ImportModStatus
}

const open = defineModel<boolean>('open', { required: true })

const { t } = useI18n()
const currentGame = useCurrentGameStore()
const { toast } = useToastStore()
const { pendingSwitch, activate } = useProfileActions()
const { mutateAsync: importProfile } = useImportProfile()
const { mutateAsync: importGroup } = useImportGroup()

const textId = useId()
const statusId = useId()

const step = ref<0 | 1>(0)
const text = ref('')
/** Path of the picked or dropped file; typing in the text area clears it. */
const file = ref<Nullable<string>>(null)
const dragging = ref(false)

const name = ref('')
const keepMissing = ref(true)
const conflict = ref<GroupConflict>('merge')
const links = ref<string[]>([])
const isImporting = ref(false)

const steps = computed(() => [
  t('dialogs.import.steps.source'),
  t('dialogs.import.steps.review'),
])

// Source and its preview

const typed = refDebounced(text, 300)
const source = computed<Nullable<ImportSource>>(() => {
  if (file.value)
    return { path: file.value }
  return typed.value.trim()
    ? { text: typed.value }
    : null
})

const { data, error, isFetching } = useImportPreview(() => currentGame.gameId, source)
const preview = computed(() => source.value
  ? data.value ?? null
  : null)
const isReading = computed(() => !!source.value && isFetching.value && !preview.value)

/** The backend's own words when the file is wrong; a generic message otherwise. */
const readError = computed(() => {
  if (!source.value || !error.value || isFetching.value)
    return ''
  const err = error.value as unknown as { code?: string, message?: string }
  return err.code === 'InvalidInput' && err.message
    ? err.message
    : t('dialogs.import.readError')
})

const fileName = computed(() => file.value?.split(/[\\/]/).pop() ?? '')

// A picked file shows its contents (a .zip's manifest) in the text area
watch(preview, (value) => {
  if (value && file.value)
    text.value = value.contents
})

function clear() {
  text.value = ''
  file.value = null
}

async function browse() {
  try {
    const picked = await openDialog({
      multiple: false,
      directory: false,
      filters: [
        {
          name: t('dialogs.import.fileType'),
          extensions: ['json', 'zip'],
        },
      ],
    })
    if (picked)
      file.value = picked
  }
  catch (err) {
    console.error('Failed to pick a file:', err)
  }
}

// Files dropped on the window while the dialog is open
let unlistenDrop: Nullable<() => void> = null

async function listenForDrops() {
  stopListening()
  const unlisten = await getCurrentWebview().onDragDropEvent(({ payload }) => {
    if (step.value !== 0)
      return
    if (payload.type === 'enter' || payload.type === 'over') {
      dragging.value = true
    }
    else if (payload.type === 'leave') {
      dragging.value = false
    }
    else if (payload.type === 'drop') {
      dragging.value = false
      const [path] = payload.paths
      if (path)
        file.value = path
    }
  })
  // Closed while the listener was being set up
  if (open.value)
    unlistenDrop = unlisten
  else
    unlisten()
}

function stopListening() {
  unlistenDrop?.()
  unlistenDrop = null
  dragging.value = false
}

onBeforeUnmount(stopListening)

watch(open, (open) => {
  if (!open) {
    stopListening()
    return
  }
  step.value = 0
  text.value = ''
  file.value = null
  listenForDrops().catch(err => console.error('Failed to listen for dropped files:', err))
}, { immediate: true })

// Review

const isGroup = computed(() => preview.value?.type === 'group')

const title = computed(() => {
  if (step.value === 0 || !preview.value)
    return t('dialogs.import.title')
  return isGroup.value
    ? t('dialogs.import.titleGroup')
    : t('dialogs.import.titleProfile')
})

const rows = computed<ImportRow[]>(() => (preview.value?.mods ?? []).map((mod, index) => ({
  n: index + 1,
  title: mod.displayName || mod.name,
  pack: mod.pack,
  enabled: mod.enabled,
  groups: mod.groups,
  status: mod.status,
})))

const statusClass: Record<ImportModStatus, string> = {
  installed: 'bg-ok-bg text-ok-fg',
  bundled: 'bg-accent-sel text-accent-pale',
  notSubscribed: 'bg-warn-bg text-warn-fg',
  localMissing: 'bg-danger-bg text-danger-fg',
}

const summary = computed(() => {
  const count = (...statuses: ImportModStatus[]) => rows.value.filter(r => statuses.includes(r.status)).length
  const groups = preview.value?.groups.length ?? 0
  return [
    {
      key: 'installed',
      count: count('installed'),
      label: t('dialogs.import.summary.installed'),
      class: 'bg-ok-bg text-ok-fg',
    },
    {
      key: 'bundled',
      count: count('bundled'),
      label: t('dialogs.import.summary.bundled'),
      class: 'bg-accent-sel text-accent-pale',
    },
    {
      key: 'missing',
      count: count('notSubscribed', 'localMissing'),
      label: t('dialogs.import.summary.missing'),
      class: 'bg-warn-bg text-warn-fg',
    },
    {
      key: 'groups',
      count: groups,
      label: t('dialogs.import.summary.groups', groups),
      class: 'bg-accent-sel text-accent-pale',
    },
  ].filter(chip => chip.count > 0)
})

/** A taken group name isn't an error: the user picks merge or rename. */
const nameError = computed(() => {
  if (!preview.value)
    return ''
  const key = isGroup.value
    ? (name.value.trim()
        ? ''
        : 'validation.groupName.required')
    : profileNameError(name.value, currentGame.profiles)
  return key
    ? t(key)
    : ''
})

const groupTaken = computed(() => {
  const trimmed = name.value.trim().toLowerCase()
  return isGroup.value && !!trimmed && currentGame.groups.some(g => g.name.toLowerCase() === trimmed)
})
const altName = computed(() => freeGroupName(name.value, currentGame.groups))
const merging = computed(() => groupTaken.value && conflict.value === 'merge')

const submitLabel = computed(() => {
  if (!isGroup.value)
    return t('dialogs.import.submitProfile')
  return merging.value
    ? t('dialogs.import.submitMerge')
    : t('dialogs.import.submitGroup')
})

const canSubmit = computed(() => !!preview.value && !nameError.value)

function toReview() {
  if (!preview.value)
    return
  name.value = preview.value.name
  keepMissing.value = true
  conflict.value = 'merge'
  links.value = []
  step.value = 1
}

function back() {
  if (step.value === 0)
    open.value = false
  else
    step.value = 0
}

async function submit() {
  const from = source.value
  if (!from || !canSubmit.value)
    return
  const gameId = currentGame.gameId
  const trimmed = name.value.trim()
  isImporting.value = true
  try {
    if (isGroup.value) {
      const groupName = groupTaken.value && !merging.value
        ? altName.value
        : trimmed
      const merged = merging.value
      const groupId = await importGroup({
        gameId,
        source: from,
        name: trimmed,
        onConflict: conflict.value,
        keepMissing: keepMissing.value,
        profiles: links.value,
      })
      open.value = false
      await navigateTo({
        path: '/groups',
        query: { group: groupId },
      })
      toast(merged
        ? t('dialogs.import.groupMerged', { name: groupName })
        : t('dialogs.import.groupImported', { name: groupName }))
    }
    else {
      const profile = await importProfile({
        gameId,
        source: from,
        name: trimmed,
        keepMissing: keepMissing.value,
      })
      open.value = false
      toast(t('dialogs.import.profileImported', { name: trimmed }))
      // With unsaved edits this asks first and stays on the current page
      activate(profile.id, () => navigateTo('/'))
    }
  }
  catch (err) {
    console.error('Failed to import:', err)
    const message = err as { code?: string, message?: string }
    toast(message.code === 'InvalidInput' || message.code === 'Conflict'
      ? message.message ?? t('dialogs.import.error')
      : t('dialogs.import.error'))
  }
  finally {
    isImporting.value = false
  }
}
</script>
