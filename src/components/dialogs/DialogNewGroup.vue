<template>
  <app-modal v-model:open="open" :title="$t('groups.new')" :width="720">
    <form id="new-group" class="flex flex-col gap-3.5" @submit.prevent="submit">
      <div class="flex flex-col gap-1.5">
        <app-input v-model="name" :label="$t('common.name')" @blur="touched = true" />
        <p v-if="nameError && (touched || name)" class="m-0 text-[13px] text-danger-fg">
          {{ nameError }}
        </p>
      </div>

      <div class="flex flex-wrap gap-4">
        <section class="flex-[3_1_280px] min-w-0 flex flex-col gap-2">
          <span class="text-[13px] text-fg-2">
            {{ $t('mods.title') }} <span class="text-muted-2">{{ $t('dialogs.newGroup.selected', { count: pickedMods.length }) }}</span>
          </span>
          <app-input v-model="query" type="search" :label="$t('dialogs.newGroup.search')" sr-only-label :placeholder="$t('dialogs.newGroup.search')" />
          <div class="flex flex-col border border-line-2 rounded-[10px] max-h-[300px] overflow-y-auto">
            <app-checkbox
              v-for="pack in mods"
              :key="pack.name"
              v-model="pickedMods"
              :value="pack.name"
              class="px-2.5 py-[7px] border-b border-[#1C2029] last:border-0 hover:bg-row-hover"
            >
              <template #label>
                <span class="flex-1 min-w-0">
                  <span class="block truncate">{{ pack.title }}</span>
                  <span class="block text-xs text-faint font-mono truncate">{{ pack.name }}</span>
                </span>
              </template>
            </app-checkbox>
            <p v-if="!mods.length" class="m-0 p-3 text-[13px] text-muted-2">
              {{ $t('dialogs.newGroup.noMatch') }}
            </p>
          </div>
        </section>

        <section class="flex-[2_1_200px] min-w-0 flex flex-col gap-2">
          <span class="text-[13px] text-fg-2">
            {{ $t('groups.linkedProfiles') }} <span class="text-muted-2">{{ $t('common.optional') }}</span>
          </span>
          <app-checkbox
            v-for="profile in gameStore.getProfiles"
            :key="profile.id"
            v-model="pickedProfiles"
            :value="profile.id"
            class="px-2.5 py-2 border border-line-2 rounded-lg"
          >
            <template #label>
              <span class="flex-1">
                <span class="block">{{ profile.name }}</span>
                <span class="block text-xs text-muted-2">{{ $t('mods.modCount', profile.mods.length) }}</span>
              </span>
            </template>
          </app-checkbox>
          <p class="m-0 text-xs text-faint">
            {{ $t('dialogs.newGroup.linkedHint') }}
          </p>
        </section>
      </div>
    </form>

    <template #footer>
      <app-button variant="secondary" @click="open = false">
        {{ $t('common.cancel') }}
      </app-button>
      <app-button type="submit" form="new-group" :disabled="!!nameError" :loading="isLoading">
        {{ $t('dialogs.newGroup.submit') }}
      </app-button>
    </template>
  </app-modal>
</template>

<script lang="ts" setup>
import type { GroupResponseDto } from '~/types/dto'

const open = defineModel<boolean>('open', { required: true })

const { t } = useI18n()
const gameStore = useGameStore()
const display = useModDisplay()
const { toast } = useToast()

const name = ref('')
const touched = ref(false)
const query = ref('')
const pickedMods = ref<string[]>([])
const pickedProfiles = ref<string[]>([])
const isLoading = ref(false)

const nameError = computed(() => groupNameError(name.value, gameStore.getGroups))

const mods = computed(() => {
  const q = query.value.trim().toLowerCase()
  return gameStore.getGameMods
    .map(pack => ({
      name: pack.name,
      title: display.title(pack.name),
    }))
    .filter(pack => !q || pack.name.toLowerCase().includes(q) || pack.title.toLowerCase().includes(q))
    .toSorted((a, b) => a.title.localeCompare(b.title))
})

watch(open, (open) => {
  if (!open)
    return
  name.value = ''
  touched.value = false
  query.value = ''
  pickedMods.value = []
  pickedProfiles.value = []
})

async function submit() {
  touched.value = true
  const gameId = gameStore.selectedGame
  if (nameError.value || !gameId)
    return
  const groupName = name.value.trim()
  isLoading.value = true
  try {
    const group = await useTauriInvoke<GroupResponseDto>('create_group', {
      payload: { gameId, name: groupName, mods: pickedMods.value },
    })
    for (const profileId of pickedProfiles.value)
      await useTauriInvoke('add_group_profile', { gameId, groupId: group.id, profileId })
    await gameStore.fetchGame()
    open.value = false
    await navigateTo({
      path: '/groups',
      query: { group: group.id },
    })
    toast(t('dialogs.newGroup.success', { name: groupName }))
  }
  catch (err) {
    console.error('Failed to create group:', err)
    toast(t('dialogs.newGroup.error'))
  }
  finally {
    isLoading.value = false
  }
}
</script>
