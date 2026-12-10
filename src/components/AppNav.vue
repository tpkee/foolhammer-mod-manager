<template>
  <nav
    :aria-label="$t('nav.label')"
    class="shrink-0 min-h-screen sticky top-0 self-start h-screen box-border bg-rail border-r border-line py-[18px] flex flex-col gap-[22px] overflow-hidden transition-[width] duration-200 motion-reduce:transition-none"
    :class="collapsed ? 'w-[68px] px-2.5' : 'w-[248px] px-3.5'"
  >
    <div class="flex items-center gap-2.5 px-1.5">
      <img src="/app-icon.png" alt="" class="size-7 shrink-0 rounded-lg">
      <span v-if="!collapsed" class="font-semibold leading-tight tracking-[-0.01em] truncate">{{ $t('app.name') }}</span>
    </div>

    <div data-tour="game" class="rounded-[10px]">
      <p v-if="!collapsed" class="mb-1.5 ml-1.5 text-[11px] font-semibold tracking-[.06em] uppercase text-muted-2">
        {{ $t('nav.game') }}
      </p>
      <DropdownMenuRoot>
        <DropdownMenuTrigger
          class="group relative isolate overflow-hidden w-full flex items-center gap-2.5 border border-line-2 rounded-[10px] bg-transparent text-left hover:bg-hover data-[state=open]:bg-hover"
          :class="collapsed ? 'p-1 justify-center' : 'p-2'"
          :aria-label="collapsed ? $t('nav.gameLabel', { name: getGameName(gameStore.selectedGame) }) : undefined"
        >
          <template v-if="gameImage && !collapsed">
            <img
              :src="gameImage"
              alt=""
              aria-hidden="true"
              class="absolute inset-0 -z-10 size-full object-cover scale-150 blur-xl saturate-150 opacity-55 transition-opacity duration-300 group-hover:opacity-75 group-data-[state=open]:opacity-75"
            >
            <span aria-hidden="true" class="absolute inset-0 -z-10 bg-linear-to-r from-rail/30 via-rail/70 to-rail/90" />
          </template>
          <game-chip :game-id="gameStore.selectedGame" class="size-9 shrink-0" />
          <template v-if="!collapsed">
            <span class="flex-1 min-w-0 [text-shadow:0_1px_2px_rgba(0,0,0,.6)]">
              <span class="block font-semibold truncate">{{ getGameName(gameStore.selectedGame) }}</span>
              <span class="block text-xs text-muted-2">{{ $t('nav.series') }}</span>
            </span>
            <IconMiChevronDown class="size-4 text-muted-2" />
          </template>
        </DropdownMenuTrigger>
        <DropdownMenuPortal>
          <DropdownMenuContent
            class="z-50 min-w-55 w-(--reka-dropdown-menu-trigger-width) p-1.5 bg-menu border border-line-3 rounded-xl shadow-menu animate-fade"
            :side-offset="6"
            align="start"
          >
            <DropdownMenuItem
              v-for="game in games"
              :key="game"
              class="flex items-center gap-2 px-2.5 py-2 rounded-lg outline-none cursor-pointer data-highlighted:bg-hover"
              @select="gameStore.setGameId(game)"
            >
              <span class="flex-1">{{ getGameName(game) }}</span>
              <span v-if="settingsStore.settings?.defaultGame === game" class="text-xs text-accent-fg">{{ $t('profiles.default') }}</span>
            </DropdownMenuItem>
          </DropdownMenuContent>
        </DropdownMenuPortal>
      </DropdownMenuRoot>
    </div>

    <div class="flex flex-col gap-0.5">
      <app-tooltip
        v-for="link in links"
        :key="link.to"
        :disabled="!collapsed"
        side="right"
        class="w-full"
      >
        <nuxt-link
          :to="link.to"
          class="w-full flex items-center gap-2.5 px-2.5 py-[9px] rounded-lg hover:bg-hover"
          :class="[
            route.path === link.to
              ? 'bg-accent-sel text-[#F3F4F6] font-semibold hover:bg-accent-sel'
              : 'text-fg-2',
            collapsed && 'justify-center',
          ]"
          :aria-label="collapsed ? link.label : undefined"
        >
          <component :is="link.icon" class="size-[18px] shrink-0" aria-hidden="true" />
          <template v-if="!collapsed">
            {{ link.label }}
            <span v-if="link.count != null" class="ml-auto text-xs font-normal text-muted-2">{{ link.count }}</span>
          </template>
        </nuxt-link>
        <template #content>
          {{ link.label }}{{ link.count != null ? ` · ${link.count}` : '' }}
        </template>
      </app-tooltip>
    </div>

    <div
      class="mt-auto flex gap-2.5"
      :class="collapsed ? 'flex-col items-center' : 'items-center justify-end px-1.5'"
    >
      <app-tooltip :side="collapsed ? 'right' : 'top'">
        <app-button
          variant="secondary"
          icon
          :aria-label="$t('tour.take')"
          @click="tour.start()"
        >
          <IconMiCircleHelp class="size-5" />
        </app-button>
        <template #content>
          {{ $t('tour.take') }}
        </template>
      </app-tooltip>

      <app-tooltip :side="collapsed ? 'right' : 'top'">
        <app-button
          variant="secondary"
          icon
          :aria-label="collapsed ? $t('nav.expand') : $t('nav.collapse')"
          :aria-expanded="!collapsed"
          @click="collapsed = !collapsed"
        >
          <IconLucidePanelLeftOpen v-if="collapsed" class="size-5" />
          <IconLucidePanelLeftClose v-else class="size-5" />
        </app-button>
        <template #content>
          {{ collapsed ? $t('nav.expand') : $t('nav.collapse') }}
        </template>
      </app-tooltip>
    </div>
  </nav>
</template>

<script lang="ts" setup>
import IconMiLayers from '~icons/mi/layers'
import IconMiList from '~icons/mi/list'
import IconMiSettings from '~icons/mi/settings'
import IconMiUsers from '~icons/mi/users'

defineProps<{
  games: string[]
}>()

const gameStore = useGameStore()
const settingsStore = useSettingsStore()
const tour = useTourStore()
const route = useRoute()
const { t } = useI18n()

const gameImage = computed(() => gameStore.selectedGame
  ? useGameImage(gameStore.selectedGame)
  : null)
const collapsed = useLocalStorage('nav-collapsed', false)

const links = computed(() => [
  {
    to: '/',
    label: t('mods.title'),
    icon: IconMiList,
    count: null,
  },
  {
    to: '/profiles',
    label: t('profiles.title'),
    icon: IconMiUsers,
    count: gameStore.getProfiles.length,
  },
  {
    to: '/groups',
    label: t('groups.title'),
    icon: IconMiLayers,
    count: gameStore.getGroups.length,
  },
  {
    to: '/settings',
    label: t('settings.title'),
    icon: IconMiSettings,
    count: null,
  },
])

function getGameName(gameId: Nullable<string>) {
  return gameId
    ? t(`games.${gameId}`)
    : t('nav.noGame')
}
</script>
