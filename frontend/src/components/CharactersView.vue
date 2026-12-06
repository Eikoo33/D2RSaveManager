<script setup lang="ts">
import { computed, nextTick, ref, watch } from 'vue'
import { api, type CharacterInfo, type CharacterRef, type FolderInfo, type StashInfo } from '../api'
import { isMule, muleRegex, store, toastError } from '../store'
import { formatDate, lang, locale, t } from '../i18n'
import FolderSidebar, { MULES_VIEW, PLAYED_VIEW, STASH_VIEW } from './FolderSidebar.vue'
import CharacterDetail from './CharacterDetail.vue'
import StashDetail from './StashDetail.vue'
import MoveMenu from './MoveMenu.vue'

const folders = ref<FolderInfo[]>([])
const characters = ref<CharacterInfo[]>([])
const folder = ref('')
const filter = ref('')
/** -1 = toutes les classes */
const classFilter = ref(-1)
/** personnages actifs : tous, joués seulement ou mules seulement */
const kindFilter = ref<'all' | 'played' | 'mules'>('all')
const sort = ref<'name' | 'level' | 'date'>('name')
const selection = ref<Set<string>>(new Set())
const opened = ref<CharacterInfo | null>(null)
const stashes = ref<StashInfo[]>([])
const openedStash = ref<StashInfo | null>(null)
/** objet à sélectionner dans la fiche ouverte (navigation depuis un autre écran) ; seq relance la sélection */
const focus = ref<{ itemId: string; seq: number } | null>(null)
let focusSeq = 0
const loading = ref(true)

async function load() {
  try {
    const [f, c, st] = await Promise.all([api.folders(), api.characters(), api.stashes()])
    folders.value = f
    characters.value = c
    stashes.value = st
    if (openedStash.value) openedStash.value = st.find((x) => x.id === openedStash.value!.id) ?? null
    if (folder.value !== STASH_VIEW && !f.some((x) => x.name === folder.value)) folder.value = ''
    // conserve la sélection et le panneau ouvert s'ils existent encore
    const ids = new Set(c.map((x) => x.id))
    selection.value = new Set([...selection.value].filter((id) => ids.has(id)))
    if (opened.value) opened.value = c.find((x) => x.id === opened.value!.id) ?? null
  } catch (e) {
    toastError(e)
  } finally {
    loading.value = false
  }
}

watch(() => store.revision, load, { immediate: true })
watch([classFilter, kindFilter], () => (selection.value = new Set()))
watch(folder, () => {
  selection.value = new Set()
  opened.value = null
  openedStash.value = null
})

// vue « Stash » : tous les coffres partagés (.d2i), ceux des personnages actifs en premier
const stashView = computed(() => folder.value === STASH_VIEW)
const sortedStashes = computed(() =>
  [...stashes.value].sort(
    (a, b) => Number(a.archived) - Number(b.archived) || a.folder.localeCompare(b.folder) || a.name.localeCompare(b.name),
  ),
)

/** ouvre la fiche demandée depuis un autre écran (nom cliquable), une fois les listes chargées */
async function applyNavigation() {
  const nav = store.navigate
  if (!nav || loading.value) return
  store.navigate = null
  const s = nav.kind === 'stash' ? stashes.value.find((x) => x.id === nav.id) : undefined
  const c = nav.kind === 'character' ? characters.value.find((x) => x.id === nav.id) : undefined
  if (!s && !c) return
  if (s) {
    folder.value = STASH_VIEW
  } else if (c) {
    folder.value = c.folder
    kindFilter.value = 'all'
    classFilter.value = -1
    filter.value = ''
  }
  // le changement de dossier ferme le panneau : on ouvre la fiche après lui
  await nextTick()
  if (s) openStash(s)
  if (c) openCharacter(c)
  focus.value = nav.itemId ? { itemId: nav.itemId, seq: ++focusSeq } : null
  if (c) {
    await nextTick()
    document.querySelector('.card.open')?.scrollIntoView({ block: 'nearest' })
  }
}
watch(() => store.navigate, applyNavigation)
watch(loading, applyNavigation)

function openCharacter(c: CharacterInfo) {
  focus.value = null
  openedStash.value = null
  opened.value = c
}

function openStash(s: StashInfo) {
  focus.value = null
  opened.value = null
  openedStash.value = s
}

// abréviation et teinte par classe : Amazone, Sorcière, Nécromancien, Paladin, Barbare, Druide, Assassin, Démoniste
const CLASS_ABBR = {
  en: ['Am', 'So', 'Ne', 'Pa', 'Ba', 'Dr', 'As', 'Wa'],
  fr: ['Am', 'So', 'Né', 'Pa', 'Ba', 'Dr', 'As', 'Dé'],
}
const CLASS_COLOR = ['#c9a84a', '#6fa8ff', '#9bd17a', '#f0d77a', '#e07a4f', '#8fbf6a', '#c58ae6', '#e0574f']

// images des classes, embarquées dans le build : src/assets/classes/<classe>.(svg|png|webp|jpg)
// une classe sans image garde son abréviation
const CLASS_FILES = ['amazon', 'sorceress', 'necromancer', 'paladin', 'barbarian', 'druid', 'assassin', 'warlock']
const classImages = import.meta.glob<string>('../assets/classes/*.{svg,png,webp,jpg,jpeg}', {
  eager: true,
  import: 'default',
})
const CLASS_IMAGE = CLASS_FILES.map(
  (name) =>
    Object.entries(classImages).find(([path]) => path.split('/').pop()!.replace(/\.\w+$/, '') === name)?.[1],
)

const norm = (s: string) =>
  s
    .normalize('NFD')
    .replace(/\p{M}+/gu, '')
    .toLowerCase()

// classes présentes dans les sauvegardes, avec leur nombre de personnages dans le dossier courant
const classes = computed(() => {
  const map = new Map<number, { id: number; name: string; count: number }>()
  for (const c of characters.value) {
    const e = map.get(c.classId) ?? { id: c.classId, name: c.className, count: 0 }
    if (c.folder === folder.value) e.count++
    map.set(c.classId, e)
  }
  return [...map.values()].sort((a, b) => a.id - b.id)
})

const visible = computed(() => {
  const f = norm(filter.value.trim())
  const list = characters.value.filter(
    (c) =>
      c.folder === folder.value &&
      (classFilter.value < 0 || c.classId === classFilter.value) &&
      (!f || norm(c.name).includes(f)),
  )
  const cmp: Record<string, (a: CharacterInfo, b: CharacterInfo) => number> = {
    name: (a, b) => a.name.localeCompare(b.name, locale.value),
    level: (a, b) => b.level - a.level || a.name.localeCompare(b.name, locale.value),
    date: (a, b) => b.lastModified - a.lastModified,
  }
  return list.sort(cmp[sort.value])
})

const currentFolder = computed(() => folders.value.find((f) => f.name === folder.value))

/** motif des mules (réglage), null si vide ou invalide */
const muleRe = computed(() => muleRegex())
/** personnages actifs : joués puis mules ; un dossier d'archive reste une seule liste */
const sections = computed(() => {
  const re = muleRe.value
  if (!re || !currentFolder.value?.active) return [{ key: 'all', title: '', items: visible.value }]
  const played = visible.value.filter((c) => !re.test(c.name))
  const mules = visible.value.filter((c) => re.test(c.name))
  return [
    { key: 'played', title: t('chars.played'), items: played },
    { key: 'mules', title: t('chars.mules'), items: mules },
  ]
    // une seule catégorie affichée : son nom est déjà le titre de la page
    .map((sec) => (kindFilter.value === 'all' ? sec : { ...sec, title: '' }))
    .filter((sec) => sec.items.length > 0 && (kindFilter.value === 'all' || kindFilter.value === sec.key))
})
/** nombre de personnages actifs joués / mules, pour le menu ; null si aucun motif de mules */
const kindCounts = computed(() => {
  const re = muleRe.value
  const active = folders.value.find((f) => f.active)
  if (!re || !active) return null
  const list = characters.value.filter((c) => c.folder === active.name)
  const mules = list.filter((c) => re.test(c.name)).length
  return { played: list.length - mules, mules }
})
/** entrée sélectionnée dans le menu : « Played characters » / « Mules » sont des vues du dossier actif */
const sidebarSelection = computed(() => {
  if (kindCounts.value && currentFolder.value?.active && kindFilter.value !== 'all') {
    return kindFilter.value === 'played' ? PLAYED_VIEW : MULES_VIEW
  }
  return folder.value
})
function selectEntry(value: string) {
  if (value === PLAYED_VIEW || value === MULES_VIEW) {
    folder.value = folders.value.find((f) => f.active)?.name ?? ''
    kindFilter.value = value === PLAYED_VIEW ? 'played' : 'mules'
  } else {
    folder.value = value
    kindFilter.value = 'all'
  }
}
/** ordre d'affichage, pour la sélection d'une plage avec Maj */
const ordered = computed(() => sections.value.flatMap((sec) => sec.items))
const selectedRefs = computed<CharacterRef[]>(() =>
  characters.value.filter((c) => selection.value.has(c.id)).map((c) => ({ folder: c.folder, name: c.name })),
)

function toggle(c: CharacterInfo, e?: MouseEvent) {
  const s = new Set(selection.value)
  if (e?.shiftKey && lastClicked && lastClicked !== c.id) {
    const ids = ordered.value.map((x) => x.id)
    const [a, b] = [ids.indexOf(lastClicked), ids.indexOf(c.id)].sort((x, y) => x - y)
    ids.slice(a, b + 1).forEach((id) => s.add(id))
  } else if (s.has(c.id)) s.delete(c.id)
  else s.add(c.id)
  lastClicked = c.id
  selection.value = s
}
let lastClicked: string | null = null

function selectAll() {
  selection.value =
    selection.value.size === ordered.value.length ? new Set() : new Set(ordered.value.map((c) => c.id))
}

function onDragStart(c: CharacterInfo, e: DragEvent) {
  const refs = selection.value.has(c.id) ? selectedRefs.value : [{ folder: c.folder, name: c.name }]
  e.dataTransfer?.setData('application/x-d2r-characters', JSON.stringify(refs))
  e.dataTransfer?.setData('text/plain', refs.map((r) => r.name).join(', '))
  if (e.dataTransfer) e.dataTransfer.effectAllowed = 'move'
}

function onMoved() {
  selection.value = new Set()
}
</script>

<template>
  <div class="layout" :class="{ 'has-drawer': opened || openedStash }">
    <FolderSidebar
      :folders="folders"
      :selected="sidebarSelection"
      :stash-count="stashes.length"
      :kind-counts="kindCounts"
      @select="selectEntry"
    />

    <main v-if="stashView" class="main">
      <div class="toolbar">
        <h2>{{ t('stash.section') }}</h2>
      </div>
      <div class="grid-wrap scroll">
        <div v-if="loading" class="empty">{{ t('loading') }}</div>
        <div v-else-if="sortedStashes.length === 0" class="empty">{{ t('stash.none') }}</div>
        <div class="grid">
          <article
            v-for="s in sortedStashes"
            :key="s.id"
            class="card stash"
            :class="{ open: openedStash?.id === s.id }"
            @click="openStash(s)"
          >
            <div class="avatar chest" aria-hidden="true">
              <svg viewBox="0 0 32 32">
                <path d="M5 14 C5 8 9 6 16 6 C23 6 27 8 27 14 Z" fill="#7a4e2a" stroke="#d4ad62" stroke-width="1.2" />
                <rect x="5" y="14" width="22" height="12" rx="1.5" fill="#5e3a1e" stroke="#d4ad62" stroke-width="1.2" />
                <path d="M5 14 H27 M10 6.8 V26 M22 6.8 V26" stroke="#d4ad62" stroke-width="1.2" />
                <rect x="14" y="12" width="4" height="5" rx="1" fill="#f0d77a" />
              </svg>
            </div>
            <div class="info">
              <div class="name">{{ s.name }}</div>
              <div class="muted">{{ t('stash.summary', { tabs: s.tabCount, items: s.itemCount }) }}</div>
              <div class="tags">
                <span v-if="s.archived" class="badge archived">{{ s.folder }}</span>
                <span v-if="s.error" class="badge warn" :title="s.error">{{ t('partial') }}</span>
              </div>
              <div class="date faint">{{ formatDate(s.lastModified) }}</div>
            </div>
          </article>
        </div>
      </div>
    </main>

    <main v-else class="main">
      <div class="toolbar">
        <h2>{{ sidebarSelection === PLAYED_VIEW ? t('chars.played') : sidebarSelection === MULES_VIEW ? t('chars.mules') : (currentFolder?.label ?? t('chars.title')) }}</h2>
        <span v-if="currentFolder && !currentFolder.active" class="badge archived" :title="t('chars.invisibleHint')">
          {{ t('chars.invisible') }}
        </span>
        <div class="spacer" />
        <input v-model="filter" type="search" :placeholder="t('chars.filter')" />
        <select v-model="classFilter" :title="t('chars.classFilter')" :class="{ on: classFilter >= 0 }">
          <option :value="-1">{{ t('chars.allClasses') }}</option>
          <option v-for="k in classes" :key="k.id" :value="k.id">{{ k.name }} ({{ k.count }})</option>
        </select>
        <select v-model="sort" :title="t('chars.sort')">
          <option value="name">{{ t('sort.name') }}</option>
          <option value="level">{{ t('sort.level') }}</option>
          <option value="date">{{ t('sort.date') }}</option>
        </select>
      </div>

      <div class="selection-bar" :class="{ show: selection.size > 0 }">
        <button class="ghost small" @click="selectAll">
          {{ selection.size === ordered.length ? t('chars.unselectAll') : t('chars.selectAll') }}
        </button>
        <span>{{ t('chars.selected', { n: selection.size }) }}</span>
        <MoveMenu :refs="selectedRefs" :folders="folders" @moved="onMoved" />
      </div>

      <div class="grid-wrap scroll">
        <div v-if="loading" class="empty">{{ t('loading') }}</div>
        <div v-else-if="ordered.length === 0" class="empty">
          {{ filter || classFilter >= 0 || kindFilter !== 'all' ? t('chars.noMatch') : t('chars.empty') }}
          <div v-if="!filter && classFilter < 0 && currentFolder && !currentFolder.active" class="faint">
            {{ t('chars.dropHint') }}
          </div>
        </div>
        <section v-for="sec in sections" :key="sec.key" class="section">
          <h3 v-if="sec.title" class="section-title">
            {{ sec.title }} <span class="faint">({{ sec.items.length }})</span>
          </h3>
          <div class="grid">
            <article
              v-for="c in sec.items"
              :key="c.id"
              class="card"
              :class="{ selected: selection.has(c.id), open: opened?.id === c.id }"
              draggable="true"
              @dragstart="onDragStart(c, $event)"
              @click="openCharacter(c)"
            >
              <label class="check" @click.stop>
                <input type="checkbox" :checked="selection.has(c.id)" @click="toggle(c, $event)" />
              </label>
              <img
                v-if="CLASS_IMAGE[c.classId]"
                class="avatar"
                :src="CLASS_IMAGE[c.classId]"
                :alt="c.className"
                :title="c.className"
                :style="{ borderColor: CLASS_COLOR[c.classId] }"
                draggable="false"
              />
              <div v-else class="avatar" aria-hidden="true" :style="{ color: CLASS_COLOR[c.classId] }">
                {{ CLASS_ABBR[lang][c.classId] ?? '?' }}
              </div>
              <div class="info">
                <div class="name">{{ c.name }}</div>
                <div class="muted">{{ c.className }} · {{ t('chars.level', { n: c.level }) }}</div>
                <div class="tags">
                  <span v-if="isMule(c.name)" class="badge mule">{{ t('mule.badge') }}</span>
                  <span v-if="c.hardcore" class="badge hc">HC</span>
                  <span v-if="c.hardcore && c.dead" class="badge dead">{{ t('dead') }}</span>
                  <span v-if="c.ladder" class="badge">Ladder</span>
                  <span v-if="c.gameVersion === 3" class="badge" title="Reign of the Warlock">RotW</span>
                  <span v-if="c.error" class="badge warn" :title="c.error">{{ t('partial') }}</span>
                  <span class="badge">{{ t('chars.items', { n: c.itemCount }) }}</span>
                </div>
                <div class="date faint">{{ formatDate(c.lastModified) }}</div>
              </div>
            </article>
          </div>
        </section>
      </div>
    </main>

    <Transition name="slide">
      <aside v-if="opened || openedStash" class="drawer">
        <CharacterDetail v-if="opened" :character="opened" :folders="folders" :focus="focus" @close="opened = null" />
        <StashDetail v-else-if="openedStash" :stash="openedStash" :focus="focus" @close="openedStash = null" />
      </aside>
    </Transition>
  </div>
</template>

<style scoped>
.layout {
  display: grid;
  grid-template-columns: 240px minmax(0, 1fr) auto;
  height: 100%;
  min-height: 0;
}
/* fiche ouverte : la liste passe sur une seule colonne étroite, la fiche prend le reste */
.layout.has-drawer {
  grid-template-columns: 240px 300px minmax(0, 1fr);
}
.layout.has-drawer .drawer {
  width: auto;
}
.layout.has-drawer .grid {
  grid-template-columns: minmax(0, 1fr);
}
.main {
  display: flex;
  flex-direction: column;
  min-height: 0;
  min-width: 0;
}
.toolbar {
  display: flex;
  align-items: center;
  gap: 10px;
  padding: 14px 18px 8px;
  flex-wrap: wrap;
}
.toolbar h2 {
  font-size: 20px;
}
.spacer {
  flex: 1;
}
select.on {
  border-color: var(--gold);
  color: var(--gold);
}
.selection-bar {
  display: flex;
  align-items: center;
  gap: 12px;
  margin: 0 18px;
  padding: 0 12px;
  max-height: 0;
  overflow: hidden;
  border-radius: 8px;
  background: #2a2118;
  border: 1px solid transparent;
  transition:
    max-height 0.18s,
    padding 0.18s,
    border-color 0.18s;
}
.selection-bar.show {
  max-height: 60px;
  padding: 8px 12px;
  border-color: var(--gold-dim);
}
.card.stash {
  border-style: dashed;
}
.chest svg {
  width: 30px;
  height: 30px;
}
.grid-wrap {
  flex: 1;
  min-height: 0;
  padding: 10px 18px 24px;
}
.section + .section {
  margin-top: 18px;
}
.section-title {
  font-size: 11.5px;
  font-weight: 600;
  text-transform: uppercase;
  letter-spacing: 0.08em;
  color: var(--muted);
  margin: 4px 0 8px;
  padding-bottom: 4px;
  border-bottom: 1px solid var(--border);
}
.grid {
  display: grid;
  grid-template-columns: repeat(auto-fill, minmax(230px, 1fr));
  gap: 10px;
}
.card {
  position: relative;
  display: flex;
  gap: 12px;
  padding: 12px;
  border-radius: var(--radius);
  background: linear-gradient(180deg, var(--panel-2), var(--panel));
  border: 1px solid var(--border);
  cursor: pointer;
  user-select: none;
  transition:
    border-color 0.12s,
    transform 0.12s,
    box-shadow 0.12s;
}
.card:hover {
  border-color: var(--border-strong);
  transform: translateY(-1px);
  box-shadow: 0 6px 18px rgba(0, 0, 0, 0.35);
}
.card.selected {
  border-color: var(--gold);
  background: linear-gradient(180deg, #2c2218, #1d1712);
}
.card.open {
  box-shadow: 0 0 0 1px var(--gold-dim) inset;
}
.check {
  position: absolute;
  top: 8px;
  right: 8px;
  opacity: 0.35;
  transition: opacity 0.12s;
}
.card:hover .check,
.card.selected .check {
  opacity: 1;
}
.check input {
  width: 16px;
  height: 16px;
  accent-color: var(--gold);
  cursor: pointer;
}
.avatar {
  width: 44px;
  height: 44px;
  flex: none;
  display: grid;
  place-items: center;
  font-family: Georgia, serif;
  font-size: 17px;
  font-weight: 700;
  border-radius: 8px;
  background: radial-gradient(circle at 30% 30%, #3a2d20, #19140f);
  border: 1px solid var(--border-strong);
}
img.avatar {
  object-fit: cover;
  background: #000;
}
.info {
  min-width: 0;
  flex: 1;
}
.name {
  font-family: Georgia, serif;
  font-size: 15.5px;
  font-weight: 600;
  color: var(--gold);
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
  padding-right: 18px;
}
.tags {
  display: flex;
  flex-wrap: wrap;
  gap: 4px;
  margin-top: 6px;
}
.date {
  font-size: 11.5px;
  margin-top: 6px;
}
.drawer {
  width: min(720px, 55vw);
  min-width: 0;
  border-left: 1px solid var(--border);
  background: rgba(20, 17, 13, 0.97);
  min-height: 0;
  height: 100%;
  overflow: hidden;
}
.slide-enter-active,
.slide-leave-active {
  transition:
    transform 0.18s ease,
    opacity 0.18s ease;
}
.slide-enter-from,
.slide-leave-to {
  transform: translateX(30px);
  opacity: 0;
}
</style>
