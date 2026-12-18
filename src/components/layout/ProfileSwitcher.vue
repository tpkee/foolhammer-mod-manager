<template>
  <DropdownMenuRoot v-if="current">
    <DropdownMenuTrigger
      data-tour="profile"
      class="flex items-center gap-2.5 py-1.5 pl-1.5 pr-3 border border-line-2 rounded-xl bg-transparent hover:bg-hover data-[state=open]:bg-hover"
    >
      <span aria-hidden="true" class="size-8 rounded-full bg-accent-bg text-accent-soft grid place-items-center font-semibold">
        {{ current.name.charAt(0).toUpperCase() }}
      </span>
      <span class="text-left">
        <span class="block text-[11px] text-muted-2 tracking-[.04em] uppercase font-semibold">{{ $t('profileSwitcher.profile') }}</span>
        <span class="block font-semibold">{{ current.name }}</span>
      </span>
      <span v-if="isDefault(current.id)" class="text-[11px] font-semibold text-accent-soft bg-accent-bg px-2 py-0.5 rounded-full">{{ $t('profiles.default') }}</span>
      <IconMiChevronDown class="size-4 text-muted-2" />
    </DropdownMenuTrigger>

    <DropdownMenuPortal>
      <DropdownMenuContent
        class="z-50 w-[300px] p-1.5 bg-menu border border-line-3 rounded-xl shadow-menu animate-fade"
        :side-offset="6"
        align="start"
        @close-auto-focus="onCloseAutoFocus"
      >
        <DropdownMenuLabel class="mx-2.5 my-1.5 text-[11px] font-semibold tracking-[.06em] uppercase text-muted-2">
          {{ $t('profileSwitcher.switch') }}
        </DropdownMenuLabel>
        <DropdownMenuRadioGroup :model-value="current.id" @update:model-value="switchTo(String($event))">
          <DropdownMenuRadioItem
            v-for="profile in currentGame.profiles"
            :key="profile.id"
            :value="profile.id"
            class="flex items-center gap-2.5 px-2.5 py-2 rounded-lg outline-none cursor-pointer data-highlighted:bg-hover data-[state=checked]:bg-accent-sel"
          >
            <span class="flex-1 min-w-0">
              <span class="block font-medium truncate">{{ profile.name }}</span>
              <span class="block text-xs text-muted-2">{{ profileMeta(profile) }}</span>
            </span>
            <span v-if="isDefault(profile.id)" class="text-[11px] text-accent-soft">{{ $t('profiles.default') }}</span>
            <DropdownMenuItemIndicator>
              <IconMiCheck class="size-4 text-accent-fg" />
            </DropdownMenuItemIndicator>
          </DropdownMenuRadioItem>
        </DropdownMenuRadioGroup>

        <DropdownMenuSeparator class="h-px bg-line-2 my-1.5 mx-1" />
        <DropdownMenuItem :class="itemClass" @select="creating = true">
          {{ $t('profileSwitcher.new') }}
        </DropdownMenuItem>
        <DropdownMenuItem :class="itemClass" @select="importing = true">
          {{ $t('profileSwitcher.import') }}
        </DropdownMenuItem>
        <DropdownMenuItem :class="itemClass" @select="exporting = true">
          {{ $t('profileSwitcher.export', { name: current.name }) }}
        </DropdownMenuItem>
        <DropdownMenuItem :class="itemClass" @select="duplicate()">
          {{ $t('profileSwitcher.duplicate', { name: current.name }) }}
        </DropdownMenuItem>
        <DropdownMenuItem :class="itemClass" @select="renaming = true">
          {{ $t('common.renameEllipsis') }}
        </DropdownMenuItem>
        <DropdownMenuItem :class="itemClass" :disabled="onlyOne" @select="merging = true">
          {{ $t('profileSwitcher.copyFrom') }}
        </DropdownMenuItem>
        <DropdownMenuItem v-if="!isDefault(current.id)" :class="itemClass" @select="setDefault()">
          {{ $t('profileSwitcher.setDefault') }}
        </DropdownMenuItem>
        <DropdownMenuSeparator class="h-px bg-line-2 my-1.5 mx-1" />
        <DropdownMenuItem class="text-danger-fg" :class="[itemClass]" :disabled="onlyOne" @select="deleting = true">
          {{ $t('profileSwitcher.delete') }}
        </DropdownMenuItem>
      </DropdownMenuContent>
    </DropdownMenuPortal>
  </DropdownMenuRoot>

  <dialog-new-profile v-model:open="creating" />
  <dialog-import v-model:open="importing" />
  <template v-if="current">
    <dialog-rename-profile v-model:open="renaming" :profile-id="current.id" />
    <dialog-merge-profile v-model:open="merging" />
    <dialog-delete-profile v-model:open="deleting" :profile-id="current.id" />
    <dialog-export v-model:open="exporting" :target="{ type: 'profile', id: current.id }" />
  </template>
  <dialog-switch-profile v-model:target="pendingSwitch" />
</template>

<script lang="ts" setup>
import type { ProfileSummary } from '~/types/games'

const { t } = useI18n()
const currentGame = useCurrentGameStore()
const draft = useDraftStore()
const { pendingSwitch, switchTo, duplicate, setDefault } = useProfileActions()

const creating = ref(false)
const renaming = ref(false)
const merging = ref(false)
const deleting = ref(false)
const importing = ref(false)
const exporting = ref(false)

const itemClass = 'px-2.5 py-2 rounded-lg outline-none cursor-pointer data-highlighted:bg-hover data-disabled:opacity-45 data-disabled:cursor-not-allowed'

const current = computed(() => currentGame.profile)
const onlyOne = computed(() => currentGame.profiles.length < 2)

function isDefault(profileId: string) {
  return currentGame.game?.defaultProfile === profileId
}

function profileMeta(profile: ProfileSummary) {
  const isCurrent = profile.id === current.value?.id
  const manual = isCurrent
    ? !draft.isAuto
    : profile.manualMode
  const on = isCurrent
    ? draft.working.mods.filter(mod => mod.enabled).length
    : profile.enabledCount
  return t('profileSwitcher.meta', {
    on,
    total: isCurrent
      ? draft.working.mods.length
      : profile.mods.length,
    order: manual
      ? t('profiles.order.custom')
      : t('profiles.order.auto'),
  })
}

// Don't pull focus back to the trigger if an item just opened a dialog
function onCloseAutoFocus(event: Event) {
  if (creating.value || renaming.value || merging.value || deleting.value || importing.value || exporting.value)
    event.preventDefault()
}
</script>
