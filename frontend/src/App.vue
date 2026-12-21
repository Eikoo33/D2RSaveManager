<script setup lang="ts">
import { computed, onMounted, onUnmounted, ref, watch } from 'vue'
import { api } from './api'
import { changed, closeToast, refreshStatus, store, toast, toastError } from './store'
import { ensureConfig } from './config'
import { formatDate, formatNumber, lang, t, tCount } from './i18n'
import CharactersView from './components/CharactersView.vue'
import ItemsView from './components/ItemsView.vue'
import CollectionView from './components/CollectionView.vue'
import BackupView from './components/BackupView.vue'
import ScansView from './components/ScansView.vue'
import TransferView from './components/TransferView.vue'
import SettingsDialog from './components/SettingsDialog.vue'
import AboutDialog from './components/AboutDialog.vue'
import DialogHost from './components/DialogHost.vue'
import UpdateBanner from './components/UpdateBanner.vue'
import GameModePicker from './components/GameModePicker.vue'

type Tab = 'characters' | 'items' | 'collection' | 'transfer' | 'backup' | 'scans'
/** onglets de l'en-tête, dans leur ordre d'affichage */
const TABS: Tab[] = ['characters', 'items', 'collection', 'transfer', 'backup', 'scans']
const savedTab = localStorage.getItem('tab') as Tab | null
const tab = ref<Tab>(savedTab && TABS.includes(savedTab) ? savedTab : 'characters')
const showSettings = ref(false)
const showAbout = ref(false)
const refreshing = ref(false)
let poll: number | undefined
/** rafraîchissement du statut : toutes les 2 s pendant que le jeu tourne (scan en continu), sinon toutes les 10 s */
const POLL_LIVE_MS = 2000
const POLL_IDLE_MS = 10000
let lastRevision = ''

const scanTitle = computed(() => {
  const s = store.status
  if (!s) return t('rescan')
  const next = s.liveScan
    ? t('scan.live')
    : s.nextScanAt
      ? t('scan.next', { date: formatDate(s.nextScanAt) })
      : t('scan.off')
  return `${t('rescan')}\n${t('scan.last', { date: formatDate(s.scannedAt) })}\n${next}`
})

/** trouvailles de la collection du mode affiché pas encore vues, d'après le statut */
const novelties = computed(() => store.status?.collectionNovelties ?? 0)

function setTab(t: Tab) {
  tab.value = t
  localStorage.setItem('tab', t)
}

// clic sur un nom de personnage ou de coffre : la fiche s'ouvre dans l'onglet Characters
watch(
  () => store.navigate,
  (nav) => {
    if (nav) setTab('characters')
  },
)

// demande d'ouverture des favoris (`openFavourites`), n'importe où : l'onglet Transfer s'ouvre, sur Favourites
watch(
  () => store.openFavourites,
  (request) => {
    if (request) setTab('transfer')
  },
)

async function rescan() {
  refreshing.value = true
  try {
    await api.rescan()
    changed()
    toast(t('rescan.done'), 'info', 2000)
  } catch (e) {
    toastError(e)
  } finally {
    refreshing.value = false
  }
}

async function tick() {
  await refreshStatus()
  // configuration lue une fois au chargement (backend arrêté : au premier statut suivant qui répond), puis relue
  // quand le statut annonce une autre version des réglages (modifiés ailleurs, backend redémarré)
  await ensureConfig(store.status?.settingsVersion)
  // le jeu (ou un autre outil) a modifié les sauvegardes : on recharge les vues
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
        <h1>D2R Save Manager</h1>
      </div>
      <!-- pastille de Collection : ses trouvailles pas encore vues, effacées en consultant l'onglet (collection.ts) -->
      <nav class="tabs" role="tablist">
        <button
          v-for="k in TABS"
          :key="k"
          role="tab"
          :class="{ on: tab === k }"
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
      <!-- mode du jeu affiché par toute l'application, ses compteurs dessous : un bloc étroit, l'en-tête tient à 1440 px -->
      <div v-if="store.status" class="mode">
        <!-- le mode affiché, toujours écrit d'après le statut : un choix pas encore validé ne s'y confond pas -->
        <div class="mode-shown" :title="t('gameMode.shown')">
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
      <button class="ghost" :disabled="refreshing" :title="scanTitle" @click="rescan">⟳</button>
      <a
        class="ghost"
        href="/user-guide.pdf"
        download="D2R-Save-Manager-user-guide.pdf"
        :title="t('userGuide')"
        :aria-label="t('userGuide')"
        >?</a
      >
      <button class="ghost" :title="t('settings')" @click="showSettings = true">⚙</button>
      <button class="ghost" :title="t('about')" :aria-label="t('about')" @click="showAbout = true">ⓘ</button>
    </header>

    <div v-if="store.offline" class="banner error" v-html="t('banner.offline')" />
    <div v-else-if="store.status && !store.status.savesDirExists" class="banner warn">
      {{ t('banner.noSaves') }} <code>{{ store.status.savesDir }}</code>
      <button class="small" @click="showSettings = true">{{ t('change') }}</button>
    </div>
    <UpdateBanner />

    <div class="content">
      <KeepAlive>
        <CharactersView v-if="tab === 'characters'" />
        <ItemsView v-else-if="tab === 'items'" />
        <CollectionView v-else-if="tab === 'collection'" />
        <TransferView v-else-if="tab === 'transfer'" />
        <BackupView v-else-if="tab === 'backup'" />
        <ScansView v-else />
      </KeepAlive>
    </div>

    <SettingsDialog v-if="showSettings" @close="showSettings = false" />
    <AboutDialog v-if="showAbout" @close="showAbout = false" />
    <DialogHost />

    <div class="toasts" aria-live="polite">
      <TransitionGroup name="toast">
        <div v-for="n in store.toasts" :key="n.id" class="toast" :class="n.kind">
          <span class="text">{{ n.text }}</span>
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
  height: 100vh;
  display: flex;
  flex-direction: column;
}
.top {
  display: flex;
  /* fenêtre étroite : l'en-tête passe sur plusieurs lignes au lieu de déborder */
  flex-wrap: wrap;
  align-items: center;
  gap: 8px 16px;
  padding: 10px 18px;
  border-bottom: 1px solid var(--border);
  background: linear-gradient(180deg, #1c1612, #14110d);
}
.brand {
  display: flex;
  align-items: center;
  gap: 10px;
}
.brand .logo {
  width: 32px;
  height: 32px;
  display: block;
}
.brand h1 {
  font-size: 19px;
  color: var(--gold);
}
.tabs {
  display: flex;
  flex-wrap: wrap;
  gap: 4px;
  margin-left: 12px;
}
.tabs button {
  background: transparent;
  border: 1px solid transparent;
  padding: 6px 14px;
  color: var(--muted);
}
.tabs button.on {
  color: var(--gold);
  border-color: var(--border-strong);
  background: var(--panel-3);
}
/* pastille des nouveautés de la collection : or sur bordure or atténué, comme le nombre d'exemplaires de l'onglet
   Objets */
.badge.novelties {
  color: var(--gold);
  border-color: var(--gold-dim);
}
.spacer {
  flex: 1;
}
.mode {
  display: flex;
  flex-direction: column;
  align-items: flex-end;
  gap: 3px;
}
.mode-shown {
  font-size: 12.5px;
  color: var(--gold);
}
.stats {
  font-size: 12.5px;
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
.toast {
  display: flex;
  align-items: flex-start;
  gap: 10px;
  padding: 10px 14px;
  border-radius: 8px;
  background: #22301f;
  border: 1px solid #3f6b37;
  box-shadow: var(--shadow);
}
/* pour une notification gardée, son bouton de fermeture en haut à droite */
.toast .text {
  flex: 1;
  overflow-wrap: anywhere;
}
.toast .close {
  flex: none;
  margin: -4px -6px 0 0;
}
.toast.error {
  background: #3a1714;
  border-color: #7a2e28;
  color: #ffd5d0;
}
.toast.info {
  background: var(--panel-3);
  border-color: var(--border-strong);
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
</style>
