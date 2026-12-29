<script setup lang="ts">
import { computed, nextTick, onMounted, onUnmounted, ref, useTemplateRef, watch } from 'vue'
import { closeToast, refreshStatus, store, type ToastAction } from './store'
import { config, ensureConfig } from './config'
import { scanNow, scans } from './scans'
import { formatDate, formatNumber, lang, t, tCount } from './i18n'
import { USER_GUIDE } from './links'
import { newerRelease } from './updateCheck'
import { forgetScroll, keepScroll, putBackScroll } from './keptScroll'
import { onDemand } from './onDemand'
import { views } from './views'
import SettingsDialog from './components/settings/SettingsDialog.vue'
import AboutDialog from './components/shell/AboutDialog.vue'
import DialogHost from './components/common/DialogHost.vue'
import UpdateBanner from './components/shell/UpdateBanner.vue'
import GameModePicker from './components/shell/GameModePicker.vue'

const CharactersView = onDemand(views.characters)
const ItemsView = onDemand(views.items)
const CollectionView = onDemand(views.collection)
const TransferView = onDemand(views.transfer)
const BackupView = onDemand(views.backup)
const ScansView = onDemand(views.scans)

type Tab = 'characters' | 'items' | 'collection' | 'transfer' | 'backup' | 'scans'
/** tabs of the header, in their display order */
const TABS: Tab[] = ['characters', 'items', 'collection', 'transfer', 'backup', 'scans']
const savedTab = localStorage.getItem('tab') as Tab | null
const tab = ref<Tab>(savedTab && TABS.includes(savedTab) ? savedTab : 'characters')
const showSettings = ref(false)
const showAbout = ref(false)
let poll: number | undefined
/** refresh of the status: every 2 s while the game runs (continuous scan), otherwise every 10 s */
const POLL_LIVE_MS = 2000
const POLL_IDLE_MS = 10000
let lastRevision = ''

const scanTitle = computed(() => {
  const s = store.status
  if (!s) return t('scans.runNow')
  const next = s.liveScan
    ? t('scan.live')
    : s.nextScanAt
      ? t('scan.next', { date: formatDate(s.nextScanAt) })
      : t('scan.off')
  return `${t('scans.runNow')}\n${t('scan.last', { date: formatDate(s.scannedAt) })}\n${next}`
})

/** finds of the collection of the mode shown that are not seen yet, from the status */
const novelties = computed(() => store.status?.collectionNovelties ?? 0)

/** game mode locked by the setting: GameModePicker shows no selector; not locked while the settings are not read */
const modeLocked = computed(() => config.settings?.gameModeLocked ?? false)

const content = useTemplateRef<HTMLElement>('content')

/** shows a tab at its top, for what another view asks to see there */
function openTab(t: Tab) {
  keepScroll(content.value!)
  tab.value = t
  localStorage.setItem('tab', t)
}

/** the user chooses a tab: it comes back where it was left, before the browser draws it */
function setTab(t: Tab) {
  openTab(t)
  void nextTick(() => putBackScroll(content.value!))
}

// the tabs show other saves
watch([() => store.status?.gameMode.gameKind, () => store.status?.gameMode.hardcore], forgetScroll)

// click on the name of a character or of a stash: its sheet opens in the Characters tab
watch(
  () => store.navigate,
  (nav) => {
    if (nav) openTab('characters')
  },
)

// request to open the favourites (`openFavourites`), from anywhere: the Transfer tab opens, on Favourites
watch(
  () => store.openFavourites,
  (request) => {
    if (request) openTab('transfer')
  },
)

/** the notification goes first: its action runs once */
function runAction(id: number, action: ToastAction) {
  closeToast(id)
  action.run()
}

async function tick() {
  await refreshStatus()
  // configuration read once at load (backend stopped: at the next status that answers), then read again when the status
  // announces another version of the settings (changed elsewhere, backend restarted)
  await ensureConfig(store.status?.settingsVersion)
  // the game (or another tool) changed the saves: the views are reloaded
  const s = store.status
  if (s && lastRevision && s.revision !== lastRevision) store.revision++
  if (s) lastRevision = s.revision
}

watch(lang, (l) => (document.documentElement.lang = l), { immediate: true })

async function loop() {
  try {
    await tick()
  } finally {
    poll = window.setTimeout(loop, store.status?.gameRunning ? POLL_LIVE_MS : POLL_IDLE_MS)
  }
}

onMounted(() => void loop())
onUnmounted(() => clearTimeout(poll))
</script>

<template>
  <div class="app">
    <header class="top">
      <div class="brand">
        <img class="logo" src="/favicon.svg" alt="" aria-hidden="true" />
        <h1 class="app-name">D2R Save Manager</h1>
      </div>
      <!-- badge of Collection: its finds not seen yet, cleared when the tab is opened (collection.ts) -->
      <nav class="tabs" role="tablist">
        <button
          v-for="k in TABS"
          :key="k"
          role="tab"
          :aria-selected="tab === k"
          @click="setTab(k)"
        >{{ t(`tab.${k}`) }}<template v-if="k === 'collection' && novelties > 0"
            >{{ ' ' }}<span
              class="badge novelties"
              role="img"
              :title="tCount('collection.novelties', novelties, { n: novelties })"
              :aria-label="tCount('collection.novelties', novelties, { n: novelties })"
              >{{ novelties }}</span
            ></template
          ></button>
      </nav>
      <div class="spacer" />
      <!-- game mode shown by the whole application, its counters below: a narrow block, the header fits in 1440 px -->
      <div v-if="store.status" class="mode" :class="{ locked: modeLocked }">
        <!-- the mode shown, always written from the status: a choice not confirmed yet is not mixed up with it -->
        <div class="mode-shown" :title="t('gameMode.shown')">
          <!-- the tip is on a span: a browser ignores the title attribute of an svg -->
          <span
            v-if="modeLocked"
            class="padlock"
            role="img"
            :title="t('gameMode.locked')"
            :aria-label="t('gameMode.locked')"
          >
            <svg viewBox="0 0 16 16" aria-hidden="true">
              <rect x="3" y="7" width="10" height="7" rx="1" />
              <path d="M5 7V5a3 3 0 0 1 6 0v2" />
            </svg>
          </span>
          {{ t(`gameMode.kind.${store.status.gameMode.gameKind}`) }} ·
          {{ t(`gameMode.hardcore.${store.status.gameMode.hardcore}`) }}
        </div>
        <GameModePicker />
        <div class="stats muted">
          {{ tCount('count.active', store.status.characterCount, { n: store.status.characterCount }) }} ·
          {{ tCount('count.archived', store.status.archivedCount, { n: store.status.archivedCount }) }} ·
          {{ tCount('count.items', store.status.itemCount, { n: formatNumber(store.status.itemCount) }) }}
        </div>
      </div>
      <span v-if="store.status?.gameRunning" class="badge warn" :title="t('game.runningHint')">
        {{ t('game.running') }}
      </span>
      <div class="icons">
        <button class="ghost" :disabled="scans.scanning" :title="scanTitle" @click="scanNow">
          <span class="sign" aria-hidden="true">⟳</span>
          <span class="word">{{ t('header.scan') }}</span>
        </button>
        <a class="ghost" v-bind="USER_GUIDE" :title="t('userGuide')" :aria-label="t('userGuide')">
          <span class="sign" aria-hidden="true">?</span>
          <span class="word">{{ t('header.guide') }}</span>
        </a>
        <button class="ghost" :title="t('settings')" @click="showSettings = true">
          <span class="sign" aria-hidden="true">⚙</span>
          <span class="word">{{ t('settings') }}</span>
        </button>
        <!-- the dot stays while a newer version exists, even when its notice was ignored -->
        <button class="ghost" :title="t('about')" @click="showAbout = true">
          <span class="sign" aria-hidden="true">ⓘ</span>
          <span class="word">{{ t('about') }}</span
          >{{ ' ' }}<span
            v-if="newerRelease"
            class="news"
            role="img"
            :title="t('update.available', { version: newerRelease.version })"
            :aria-label="t('update.available', { version: newerRelease.version })"
          />
        </button>
      </div>
    </header>

    <div v-if="store.offline" class="banner error" v-html="t('banner.offline')" />
    <div v-else-if="store.status && !store.status.savesDirExists" class="banner warn">
      {{ t('banner.noSaves') }} <code>{{ store.status.savesDir }}</code>
      <button class="small" @click="showSettings = true">{{ t('change') }}</button>
    </div>
    <UpdateBanner />

    <div ref="content" class="content">
      <!-- a view is kept alive once its file is loaded: `include` matches no name before. Left while its file loads, it
           would otherwise be mounted behind the tab shown, and Collection would mark its finds as seen -->
      <KeepAlive :include="/./">
        <CharactersView v-if="tab === 'characters'" />
        <ItemsView v-else-if="tab === 'items'" />
        <CollectionView v-else-if="tab === 'collection'" />
        <TransferView v-else-if="tab === 'transfer'" />
        <BackupView v-else-if="tab === 'backup'" />
        <ScansView v-else />
      </KeepAlive>
    </div>

    <SettingsDialog v-if="showSettings" @close="showSettings = false" @open-tab="setTab" />
    <AboutDialog v-if="showAbout" @close="showAbout = false" />
    <DialogHost />

    <div class="toasts" aria-live="polite">
      <TransitionGroup name="toast">
        <div v-for="n in store.toasts" :key="n.id" class="toast floats">
          <span class="text" :class="{ 'error-text': n.kind === 'error' }">{{ n.text }}</span>
          <button v-if="n.action" type="button" class="small action" @click="runAction(n.id, n.action)">
            {{ n.action.label }}
          </button>
          <button
            v-if="n.closable"
            type="button"
            class="close ghost"
            :aria-label="t('toast.close')"
            :title="t('toast.close')"
            @click="closeToast(n.id)"
          >
            ✕
          </button>
        </div>
      </TransitionGroup>
    </div>
  </div>
</template>

<style scoped>
.app {
  height: var(--screen-height);
  display: flex;
  flex-direction: column;
}
/* stone plate; under it, a double line: 1 px gold, 2 px dark, 1 px deep gold */
.top {
  display: flex;
  /* narrow window: the header takes several lines instead of overflowing */
  flex-wrap: wrap;
  align-items: center;
  --header-gap: 18px;
  gap: 8px var(--header-gap);
  min-height: 80px;
  padding: 4px 16px 7px;
  border-bottom: 1px solid var(--gold);
  background: linear-gradient(#211d1a, #161412);
  box-shadow:
    inset 0 -2px 0 #0c0b0a,
    inset 0 -3px 0 var(--gold-deep);
}
.brand {
  display: flex;
  align-items: center;
  gap: 10px;
}
.brand .logo {
  width: 30px;
  height: 30px;
  display: block;
}
.brand h1 {
  font-size: 19px;
  letter-spacing: 0.06em;
  white-space: nowrap;
  color: var(--gold-pale);
}
/* the open tab, its gold line and its gem: shared rules of style.css (button[role='tab']) */
.tabs {
  --tab-color: #c9b48c;
  --tab-open-color: #f0d48a;
  --tab-inset: 11px;
  display: flex;
  flex-wrap: wrap;
  gap: 2px;
}
.tabs button {
  height: 38px;
  padding: 0 var(--tab-inset);
  font-size: 15.5px;
  letter-spacing: 0.03em;
}
/* badge of the new finds of the collection: gold on a dim gold border, like the number of copies of the Items tab; its
   number keeps the font of the numbers */
.badge.novelties {
  font-family: var(--body);
  letter-spacing: 0;
  color: var(--gold);
  border-color: var(--gold-dim);
}
.spacer {
  flex: 1;
  /* empty, it must not cost a second gap: the header fits in 1440 px in French too */
  margin-left: calc(-1 * var(--header-gap));
}
.mode {
  display: flex;
  flex-direction: column;
  align-items: flex-end;
  gap: 2px;
}
.mode-shown {
  font-size: 12.5px;
  color: var(--gold-pale);
}
/* game mode locked: no selector, the mode is larger, after a small padlock */
.mode.locked {
  gap: 4px;
}
.mode.locked .mode-shown {
  display: flex;
  align-items: center;
  gap: 8px;
  font-size: 15px;
}
.padlock {
  display: flex;
}
.padlock svg {
  width: 13px;
  height: 13px;
  fill: none;
  stroke: var(--gold);
  stroke-width: 1.5;
}
.stats {
  font-size: 12.5px;
}
/* buttons of the header: they stay together, on the right, when the header takes several lines */
.icons {
  display: flex;
  align-items: center;
  gap: 2px;
  margin-left: auto;
}
/* a sign, then its word under it. One width for the four: the width of the header is known (thresholds below) */
.icons .ghost {
  position: relative;
  display: grid;
  justify-items: center;
  width: 52px;
  padding: 2px 0;
}
.sign {
  font-size: 17px;
  line-height: 22px;
}
.word {
  font-size: 12px;
  line-height: 15px;
  white-space: nowrap;
}
/* dot of a newer version, in the turquoise of its notice, cut out of the metal of the header */
.news {
  position: absolute;
  top: 2px;
  right: 10px;
  width: 8px;
  height: 8px;
  border-radius: 50%;
  background: #5fd6cc;
  box-shadow: 0 0 0 2px #161412;
}
.content {
  flex: 1;
  min-height: 0;
}
.banner {
  padding: 8px 18px;
  font-size: 13px;
  display: flex;
  gap: 10px;
  align-items: center;
}
.banner.error {
  background: #3a1714;
  color: #ffb3ab;
}
.banner.warn {
  background: #33280f;
  color: #ffd98a;
}
.toasts {
  position: fixed;
  bottom: 18px;
  right: 18px;
  display: flex;
  flex-direction: column;
  gap: 8px;
  z-index: 200;
  max-width: 440px;
}
/* message of the last action: the dark plate of what floats (.floats of style.css), one gold hairline whatever its kind;
   only the text of a failure is red (.error-text) */
.toast {
  display: flex;
  align-items: flex-start;
  gap: 10px;
  padding: 10px 14px;
  border-color: var(--gold);
}
/* for a notification that stays, its close button at the top right */
.toast .text {
  flex: 1;
  overflow-wrap: anywhere;
}
/* level with the first line of the text */
.toast .action {
  flex: none;
  margin: -3px 0;
}
.toast .close {
  flex: none;
  margin: -4px -6px 0 0;
}
.toast-enter-active,
.toast-leave-active {
  transition: all 0.2s;
}
.toast-enter-from,
.toast-leave-to {
  opacity: 0;
  transform: translateY(8px);
}
/* the logo alone: with its title, the header needs up to 1651 px to stay on one line (French, new finds, game
   running). At the first zoom step, a window of 1900 px gives a page of 1652 px. The title only leaves the screen: a
   screen reader still reads it */
@media (max-width: 1900px) {
  .brand h1 {
    position: absolute;
    width: 1px;
    height: 1px;
    overflow: hidden;
    clip-path: inset(50%);
  }
}
/* narrow window: tighter tabs. At their normal size, the header needs up to 1435 px to stay on one line (French, new
   finds, game running) */
@media (max-width: 1439px) {
  .top {
    --header-gap: 10px;
  }
  .tabs {
    --tab-inset: 7px;
  }
  .tabs button {
    font-size: 13px;
  }
}
/* narrower: the French header with new finds still holds on one line at 1100 px; only the game running wraps it */
@media (max-width: 1270px) {
  .top {
    padding-inline: 8px;
  }
  .tabs {
    --tab-inset: 5px;
    gap: 0;
  }
  .icons {
    gap: 0;
  }
  .icons .ghost {
    width: 44px;
  }
  .word {
    font-size: 11px;
  }
}
</style>
