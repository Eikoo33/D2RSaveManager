<script setup lang="ts">
import { computed, nextTick, onActivated, onBeforeUnmount, onDeactivated, onMounted, ref, watch } from 'vue'
import { api, type CharacterInfo, type CharacterRef, type FolderInfo, type StashInfo } from '../api'
import { isMule, muleRegex, store, toastError } from '../store'
import { formatDate, formatNumber, locale, t, tCount } from '../i18n'
import { openWindows } from '../escape'
import { normalizeSearchText } from '../searchText'
import FolderSidebar, { MULES_VIEW, PLAYED_VIEW, STASH_VIEW } from './FolderSidebar.vue'
import CharacterDetail from './CharacterDetail.vue'
import StashDetail from './StashDetail.vue'
import MoveMenu from './MoveMenu.vue'
import { freeSpace } from '../freeSpace'
import { noSaveInMode } from '../gameMode'
import SizeSelect from './SizeSelect.vue'
import FolderBadge from './FolderBadge.vue'
import CharacterCard from './CharacterCard.vue'
import CharacterRow from './CharacterRow.vue'

const folders = ref<FolderInfo[]>([])
const characters = ref<CharacterInfo[]>([])
const folder = ref('')
const filter = ref('')
/** -1 = all the classes */
const classFilter = ref(-1)
/** active characters: all, played only or mules only */
const kindFilter = ref<'all' | 'played' | 'mules'>('all')
const sort = ref<'name' | 'level' | 'date'>('name')
const selection = ref<Set<string>>(new Set())
const opened = ref<CharacterInfo | null>(null)
const stashes = ref<StashInfo[]>([])
const openedStash = ref<StashInfo | null>(null)
/** item to select in the open sheet (navigation from another screen); seq starts the selection again */
const focus = ref<{ itemId: string; seq: number } | null>(null)
let focusSeq = 0
const loading = ref(true)

/**
 * Search for room on the mules: chosen item size ("2x2"), '' = none. The number of spots of each mule is computed as in
 * its free space panel (freeSpace.ts), from its sheet; the sheets read are kept until the next scan.
 */
const spaceSize = ref('')
const spaceCounts = ref(new Map<string, Record<string, number>>())
const spaceLoading = ref(false)
const sizeKey = (w: number, h: number) => `${w}x${h}`
watch(
  () => store.revision,
  () => (spaceCounts.value = new Map()),
)
async function loadSpaces(list: CharacterInfo[]) {
  const missing = list.filter((c) => isMule(c.name) && !spaceCounts.value.has(c.id))
  if (!spaceSize.value || missing.length === 0) return
  spaceLoading.value = true
  try {
    const details = await Promise.all(missing.map((c) => api.character(c.folder, c.name)))
    const next = new Map(spaceCounts.value)
    missing.forEach((c, i) => {
      const fs = freeSpace(details[i].items, details[i].hiddenCells)
      next.set(c.id, Object.fromEntries(fs.fits.map((f) => [sizeKey(f.w, f.h), f.n])))
    })
    spaceCounts.value = next
  } catch (e) {
    toastError(e)
  } finally {
    spaceLoading.value = false
  }
}
/** shape of the chosen size, for the badge of the cards and of the rows */
const shapeStyle = computed(() => {
  const [w, h] = spaceSize.value.split('x').map(Number)
  return { '--w': w, '--h': h }
})
const shapeCells = computed(() => {
  const [w, h] = spaceSize.value.split('x').map(Number)
  return w * h
})
/** number of spots of the chosen size on a mule; undefined until its sheet is read */
const spaceFor = (c: CharacterInfo) => spaceCounts.value.get(c.id)?.[spaceSize.value]

async function load() {
  try {
    const [f, c, st] = await Promise.all([api.folders(), api.characters(), api.stashes()])
    folders.value = f
    characters.value = c
    stashes.value = st
    if (openedStash.value) openedStash.value = st.find((x) => x.id === openedStash.value!.id) ?? null
    if (folder.value !== STASH_VIEW && !f.some((x) => x.name === folder.value)) folder.value = ''
    // keeps the selection and the open panel if they still exist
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

// "Stash" view: the shared stashes (.d2i) of the saves folder, by name
const stashView = computed(() => folder.value === STASH_VIEW)
const sortedStashes = computed(() => [...stashes.value].sort((a, b) => a.name.localeCompare(b.name)))

/** opens the sheet asked by another screen (clickable name), once the lists are loaded */
async function applyNavigation() {
  const nav = store.navigate
  if (!nav || loading.value) return
  store.navigate = null
  const s = nav.kind === 'stash' ? stashes.value.find((x) => x.id === nav.id) : undefined
  const c = nav.kind === 'character' ? characters.value.find((x) => x.id === nav.id) : undefined
  if (s) {
    folder.value = STASH_VIEW
  } else if (c) {
    folder.value = c.folder
    kindFilter.value = 'all'
    classFilter.value = -1
    filter.value = ''
  } else return
  // the change of folder closes the panel: the sheet is opened after it
  await nextTick()
  if (s) openStash(s)
  if (c) openCharacter(c)
  focus.value = nav.itemId ? { itemId: nav.itemId, seq: ++focusSeq } : null
  if (c) {
    await nextTick()
    document.querySelector('.character-row.open')?.scrollIntoView({ block: 'nearest' })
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

/**
 * Escape closes the sheet of a character, like its cross, when nothing else has a use for the key: neither a card, a
 * menu nor a window that has just closed (it stops the event, or prevents its default action), nor a window still open,
 * nor a search field that holds a text. Listened to on the window, after everything that listens to the page.
 */
function onEscape(e: KeyboardEvent) {
  if (e.key !== 'Escape' || e.defaultPrevented || openWindows().length) return
  if ((e.target as Element).closest<HTMLInputElement>('input[type="search"]')?.value) return
  opened.value = null
}
const listen = () => window.addEventListener('keydown', onEscape)
const ignore = () => window.removeEventListener('keydown', onEscape)
// the tab is kept alive behind the others
onMounted(listen)
onActivated(listen)
onDeactivated(ignore)
onBeforeUnmount(ignore)

// classes present in the saves, with their number of characters in the current folder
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
  const f = normalizeSearchText(filter.value.trim())
  const list = characters.value.filter(
    (c) =>
      c.folder === folder.value &&
      (classFilter.value < 0 || c.classId === classFilter.value) &&
      (!f || normalizeSearchText(c.name).includes(f)) &&
      // search for room: only the mules where the chosen size still fits
      (!spaceSize.value || (isMule(c.name) && (spaceFor(c) ?? 0) > 0)),
  )
  const cmp: Record<string, (a: CharacterInfo, b: CharacterInfo) => number> = {
    name: (a, b) => a.name.localeCompare(b.name, locale.value),
    level: (a, b) => b.level - a.level || a.name.localeCompare(b.name, locale.value),
    date: (a, b) => b.lastModified - a.lastModified,
  }
  // search for room: the mules with the most room first
  if (spaceSize.value) return list.sort((a, b) => spaceFor(b)! - spaceFor(a)! || cmp.name(a, b))
  return list.sort(cmp[sort.value])
})
/** mules of the current folder (name and class filters included), whose free room has to be read */
const folderMules = computed(() =>
  characters.value.filter(
    (c) => c.folder === folder.value && isMule(c.name) && (classFilter.value < 0 || c.classId === classFilter.value),
  ),
)
watch([spaceSize, folderMules], () => loadSpaces(folderMules.value))
// the "Played characters" view has no mules: the search for room stops
watch(kindFilter, (k) => {
  if (k === 'played') spaceSize.value = ''
})

const currentFolder = computed(() => folders.value.find((f) => f.name === folder.value))

/** pattern of the mules (setting), null if empty or invalid */
const muleRe = computed(() => muleRegex())
/** active characters: played then mules; an archive folder stays a single list */
const sections = computed(() => {
  const re = muleRe.value
  if (!re || !currentFolder.value?.active) return [{ key: 'all', title: '', items: visible.value }]
  const played = visible.value.filter((c) => !re.test(c.name))
  const mules = visible.value.filter((c) => re.test(c.name))
  return [
    { key: 'played', title: t('chars.played'), items: played },
    { key: 'mules', title: t('chars.mules'), items: mules },
  ]
    // a single category shown: its name is already the title of the page
    .map((sec) => (kindFilter.value === 'all' ? sec : { ...sec, title: '' }))
    .filter((sec) => sec.items.length > 0 && (kindFilter.value === 'all' || kindFilter.value === sec.key))
})
/** number of active characters, played / mules, for the menu; null without a mule pattern */
const kindCounts = computed(() => {
  const re = muleRe.value
  const active = folders.value.find((f) => f.active)
  if (!re || !active) return null
  const list = characters.value.filter((c) => c.folder === active.name)
  const mules = list.filter((c) => re.test(c.name)).length
  return { played: list.length - mules, mules }
})
/** entry selected in the menu: "Played characters" / "Mules" are views of the active folder */
const sidebarSelection = computed(() => {
  if (kindCounts.value && currentFolder.value?.active && kindFilter.value !== 'all') {
    return kindFilter.value === 'played' ? PLAYED_VIEW : MULES_VIEW
  }
  return folder.value
})
function selectEntry(value: string) {
  if (value === PLAYED_VIEW || value === MULES_VIEW) {
    folder.value = folders.value.find((f) => f.active)!.name
    kindFilter.value = value === PLAYED_VIEW ? 'played' : 'mules'
  } else {
    folder.value = value
    kindFilter.value = 'all'
  }
}
/** display order, for the selection of a range with Shift */
const ordered = computed(() => sections.value.flatMap((sec) => sec.items))
const selectedRefs = computed<CharacterRef[]>(() =>
  characters.value.filter((c) => selection.value.has(c.id)).map((c) => ({ folder: c.folder, name: c.name })),
)

function toggle(c: CharacterInfo, e: MouseEvent) {
  const s = new Set(selection.value)
  if (e.shiftKey && lastClicked && lastClicked !== c.id) {
    const ids = ordered.value.map((x) => x.id)
    const [a, b] = [ids.indexOf(lastClicked), ids.indexOf(c.id)].sort((x, y) => x - y)
    ids.slice(a, b + 1).forEach((id) => s.add(id))
  } else if (s.has(c.id)) s.delete(c.id)
  else s.add(c.id)
  lastClicked = c.id
  selection.value = s
}
let lastClicked: string | null = null

/**
 * click on a card or a row: Ctrl or Shift ticks it (a range with Shift) without opening the sheet, otherwise the sheet
 * opens
 */
function onCardClick(c: CharacterInfo, e: MouseEvent) {
  if (e.ctrlKey || e.shiftKey) toggle(c, e)
  else openCharacter(c)
}

/** selects all the characters shown (filters respected) */
function selectAll() {
  selection.value = new Set(ordered.value.map((c) => c.id))
}

function unselectAll() {
  selection.value = new Set()
}
/** all the characters shown are already selected (or there is none) */
const allSelected = computed(() => ordered.value.every((c) => selection.value.has(c.id)))

function onDragStart(c: CharacterInfo, e: DragEvent) {
  const refs = selection.value.has(c.id) ? selectedRefs.value : [{ folder: c.folder, name: c.name }]
  const dt = e.dataTransfer!
  dt.setData('application/x-d2r-characters', JSON.stringify(refs))
  dt.setData('text/plain', refs.map((r) => r.name).join(', '))
  dt.effectAllowed = 'move'
}

/** Badges of the card of a shared stash (quantities, quality colour), shown when not zero. */
const STASH_COUNTS = [
  ['runes', ''],
  ['gems', ''],
  ['materials', ''],
  ['uniques', 'q-unique'],
  ['sets', 'q-set'],
  ['runewords', 'q-runeword'],
] as const

function stashBadges(s: StashInfo) {
  const badges: { key: string; cls: string; text: string }[] = STASH_COUNTS.filter(([key]) => s[key] > 0).map(
    ([key, cls]) => ({ key, cls, text: t(`stash.card.${key}`, { n: formatNumber(s[key]) }) }),
  )
  if (s.gold > 0) badges.push({ key: 'gold', cls: '', text: t('stash.card.gold', { gold: formatNumber(s.gold) }) })
  return badges
}

function onMoved() {
  selection.value = new Set()
}
</script>

<template>
  <div class="layout" :class="{ 'has-drawer': opened || openedStash, 'stash-view': stashView }">
    <FolderSidebar
      :folders="folders"
      :selected="sidebarSelection"
      :stash-count="stashes.length"
      :kind-counts="kindCounts"
      @select="selectEntry"
    />

    <main v-if="stashView" class="main window side">
      <h2 class="window-title">{{ t('stash.section') }}</h2>
      <div class="grid-wrap scroll">
        <div v-if="loading" class="empty">{{ t('loading') }}</div>
        <div v-else-if="sortedStashes.length === 0" class="empty">{{ noSaveInMode ?? t('stash.none') }}</div>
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
                <g stroke="currentColor" stroke-width="1.2">
                  <path d="M5 14 C5 8 9 6 16 6 C23 6 27 8 27 14 Z" fill="#7a4e2a" />
                  <rect x="5" y="14" width="22" height="12" rx="1.5" fill="#5e3a1e" />
                  <path d="M5 14 H27 M10 6.8 V26 M22 6.8 V26" />
                </g>
                <rect x="14" y="12" width="4" height="5" rx="1" fill="#f0d77a" />
              </svg>
            </div>
            <div class="info">
              <div class="name">{{ s.name }}</div>
              <div class="muted">
                {{ tCount('count.tabs', s.tabCount, { n: s.tabCount }) }} ·
                {{ tCount('count.items', s.itemCount, { n: s.itemCount }) }}
              </div>
              <div class="tags">
                <span v-if="s.error" class="badge warn" :title="s.error">{{ t('partial') }}</span>
                <span v-for="b in stashBadges(s)" :key="b.key" class="badge" :class="b.cls">{{ b.text }}</span>
              </div>
              <div class="date faint">{{ formatDate(s.lastModified) }}</div>
            </div>
          </article>
        </div>
      </div>
    </main>

    <main v-else class="main window side">
      <h2 class="window-title">
        {{
          sidebarSelection === PLAYED_VIEW
            ? t('chars.played')
            : sidebarSelection === MULES_VIEW
              ? t('chars.mules')
              : (currentFolder?.label ?? t('chars.title'))
        }}
      </h2>
      <div class="toolbar">
        <FolderBadge v-if="currentFolder && !currentFolder.active" :title="t('chars.invisibleHint')">
          {{ t('chars.invisible') }}
        </FolderBadge>
        <input v-model="filter" type="search" :placeholder="t('chars.filter')" />
        <select v-model="classFilter" :title="t('chars.classFilter')" :class="{ on: classFilter >= 0 }">
          <option :value="-1">{{ t('chars.allClasses') }}</option>
          <option v-for="k in classes" :key="k.id" :value="k.id">{{ k.name }} ({{ k.count }})</option>
        </select>
        <div v-if="folderMules.length > 0 && kindFilter !== 'played'" class="form-field">
          <label id="free-space-label" class="field-label" for="free-space">{{ t('chars.spaceLabel') }}</label>
          <SizeSelect id="free-space" v-model="spaceSize" label-id="free-space-label" />
        </div>
        <label class="form-field">
          <span class="field-label">{{ t('chars.sort') }}</span>
          <select v-model="sort" :title="t('chars.sort')" :disabled="!!spaceSize">
            <option value="name">{{ t('sort.name') }}</option>
            <option value="level">{{ t('sort.level') }}</option>
            <option value="date">{{ t('sort.date') }}</option>
          </select>
        </label>
        <div class="select-actions">
          <button class="small" :disabled="allSelected" @click="selectAll">
            <svg viewBox="0 0 16 16" width="14" height="14" aria-hidden="true">
              <rect x="1.5" y="1.5" width="13" height="13" rx="2" fill="none" stroke="currentColor" stroke-width="1.5" />
              <path d="M4.5 8.2l2.4 2.4 4.6-5" fill="none" stroke="currentColor" stroke-width="1.8" />
            </svg>
            {{ t('chars.selectAll') }}
          </button>
          <button class="small" :disabled="selection.size === 0" @click="unselectAll">
            <svg viewBox="0 0 16 16" width="14" height="14" aria-hidden="true">
              <rect x="1.5" y="1.5" width="13" height="13" rx="2" fill="none" stroke="currentColor" stroke-width="1.5" />
            </svg>
            {{ t('chars.unselectAll') }}
          </button>
        </div>
      </div>

      <div class="selection-bar" :class="{ show: selection.size > 0 }">
        <span>{{ tCount('chars.selected', selection.size, { n: selection.size }) }}</span>
        <MoveMenu :refs="selectedRefs" :folders="folders" @moved="onMoved" />
      </div>

      <div class="grid-wrap scroll" :class="{ checking: selection.size > 0 }">
        <div v-if="loading || (spaceSize && spaceLoading)" class="empty">{{ t('loading') }}</div>
        <div v-else-if="ordered.length === 0" class="empty">
          {{
            spaceSize
              ? t('chars.spaceNone', { size: spaceSize.replace('x', '×') })
              : filter || classFilter >= 0 || kindFilter !== 'all'
                ? t('chars.noMatch')
                : (noSaveInMode ?? t('chars.empty'))
          }}
          <div v-if="!filter && classFilter < 0 && currentFolder && !currentFolder.active" class="faint">
            {{ t('chars.dropHint') }}
          </div>
        </div>
        <section v-for="sec in sections" :key="sec.key" class="section">
          <h3 v-if="sec.title" class="section-title">
            {{ sec.title }} <span class="faint">({{ sec.items.length }})</span>
          </h3>
          <!-- cards over the full width; one line per character beside an open sheet -->
          <div :class="opened ? 'rows' : 'grid'">
            <component
              :is="opened ? CharacterRow : CharacterCard"
              v-for="c in sec.items"
              :key="c.id"
              :character="c"
              :selected="selection.has(c.id)"
              :open="opened ? opened.id === c.id : undefined"
              @dragstart="onDragStart(c, $event)"
              @click="onCardClick(c, $event)"
              @toggle="toggle(c, $event)"
            >
              <span
                v-if="spaceSize"
                class="badge space"
                :title="
                  tCount('chars.spaceCount', spaceFor(c)!, { n: spaceFor(c)!, size: spaceSize.replace('x', '×') })
                "
              >
                <!-- shape of the item, cell by cell, then the number of spots in plain text -->
                <span class="shape" :style="shapeStyle" aria-hidden="true">
                  <span v-for="i in shapeCells" :key="i" class="cell" />
                </span>
                {{
                  opened ? formatNumber(spaceFor(c)!) : tCount('chars.spaceBadge', spaceFor(c)!, { n: spaceFor(c)! })
                }}
              </span>
            </component>
          </div>
        </section>
      </div>
    </main>

    <Transition name="slide">
      <aside v-if="opened || openedStash" class="drawer window">
        <CharacterDetail v-if="opened" :character="opened" :folders="folders" :focus="focus" @close="opened = null" />
        <StashDetail v-else :stash="openedStash!" :focus="focus" @close="openedStash = null" />
      </aside>
    </Transition>
  </div>
</template>

<style scoped>
.layout {
  /* list beside an open sheet: one line per character */
  --list-width: 264px;
  display: grid;
  grid-template-columns: 240px minmax(0, 1fr) auto;
  height: 100%;
  min-height: 0;
  padding: var(--window-gap);
}
/* the shared stashes keep their cards beside an open sheet: they need more width */
.layout.stash-view {
  --list-width: 300px;
}
/* open sheet (character or stash): the list becomes a single narrow column, the sheet takes the rest */
.layout.has-drawer {
  grid-template-columns: 240px calc(var(--list-width) + var(--window-gap)) minmax(0, 1fr);
}
/* gap between two windows: a margin, so that no gap is left on the right while no sheet is open */
.main,
.drawer {
  margin-left: var(--window-gap);
}
.layout.has-drawer .drawer {
  width: auto;
}
.layout.has-drawer .grid {
  grid-template-columns: minmax(0, 1fr);
}
.toolbar {
  display: flex;
  /* the controls on one line, whether they have a label above them or not */
  align-items: flex-end;
  gap: 10px;
  padding: 12px 14px 8px;
  flex-wrap: wrap;
}
/* filter with its label above; its column follows its longest value, which is never cut */
.form-field {
  display: grid;
  grid-template-columns: 1fr;
  gap: 2px;
}
.field-label {
  font-size: 12px;
  color: var(--muted);
}
/* open sheet (narrow list): the name and the class on a line each, then the two labelled filters side by side */
.layout.has-drawer .toolbar {
  column-gap: 6px;
}
.layout.has-drawer .toolbar > :is(input, select) {
  flex: 1 1 100%;
  min-width: 0;
}
.layout.has-drawer .form-field {
  flex: 1 1 0;
}
/* the two selection buttons are never separated by the line wrap of the toolbar */
.select-actions {
  display: flex;
  gap: 10px;
  flex: none;
}
/* framed buttons, icon before the label, same height as the selectors next to them */
.select-actions button {
  display: inline-flex;
  align-items: center;
  gap: 6px;
  padding: 7px 10px;
  white-space: nowrap;
}
/* open sheet (narrow list): they take their own line, under the filters, aligned to the left; tighter, and one under
   the other rather than out of the window when their labels are too long */
.layout.has-drawer .select-actions {
  flex: 1 1 100%;
  flex-wrap: wrap;
  gap: 6px;
}
.layout.has-drawer .select-actions button {
  padding-inline: 6px;
}
select.on {
  border-color: var(--gold);
  color: var(--gold);
}
.selection-bar {
  display: flex;
  align-items: center;
  gap: 12px;
  margin: 0 14px;
  padding: 0 12px;
  max-height: 0;
  overflow: hidden;
  border-radius: var(--radius);
  background: var(--chosen-bg);
  border: 1px solid transparent;
  transition:
    max-height 0.18s,
    padding 0.18s,
    border-color 0.18s;
}
/* the destination list shrinks with the window of the list */
.selection-bar > .move {
  min-width: 0;
}
.selection-bar.show {
  max-height: 60px;
  padding: 8px 12px;
  border-color: var(--gold-dim);
}
/* Stashes without an open sheet: one card per line, all as wide as the widest (at least 230px), the name of the stash
   in full on one line (no ellipsis). With an open sheet, the rule .layout.has-drawer .grid wins: column of 300px,
   badges on several lines. */
.stash-view .grid {
  grid-template-columns: max-content;
  justify-content: start;
}
.card.stash {
  border-style: dashed;
  width: 100%;
  min-width: 230px;
}
.card.stash .name {
  overflow: visible;
  text-overflow: clip;
}
/* open sheet (column of 300px): the name of the stash wraps instead of overflowing the card */
.layout.has-drawer .card.stash .name {
  white-space: normal;
  overflow-wrap: anywhere;
}
.chest {
  color: var(--gold);
}
.chest svg {
  width: 30px;
  height: 30px;
}
.grid-wrap {
  flex: 1;
  min-height: 0;
  padding: 10px 14px 24px;
}
.section + .section {
  margin-top: 18px;
}
.grid {
  display: grid;
  grid-template-columns: repeat(auto-fill, minmax(230px, 1fr));
  gap: 10px;
}
/* card of a shared stash (the one of a character is CharacterCard, whose look it takes) */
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
.card.open {
  box-shadow: 0 0 0 1px var(--gold-dim) inset;
}
.avatar {
  width: 44px;
  height: 44px;
  flex: none;
  display: grid;
  place-items: center;
  font-size: 17px;
  font-weight: 700;
  border-radius: var(--radius);
  background: radial-gradient(circle at 30% 30%, var(--panel-3), var(--panel));
  border: 1px solid var(--border-strong);
}
.info {
  min-width: 0;
  flex: 1;
}
.name {
  font-size: 15.5px;
  font-weight: 600;
  color: var(--gold);
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
  padding-right: 18px;
}
.badge.space {
  display: inline-flex;
  align-items: center;
  gap: 5px;
  color: #a6e0a6;
  border-color: #2f7a3a;
  background: rgba(24, 92, 38, 0.35);
  font-weight: 600;
  font-variant-numeric: tabular-nums;
}
/* on a row, the room goes to the name */
.rows .badge.space {
  flex: none;
  padding-inline: 4px;
}
/* shape of the item, cell by cell (as in the free space panel of a mule) */
.badge.space .shape {
  display: inline-grid;
  grid-template-columns: repeat(var(--w), 4px);
  grid-template-rows: repeat(var(--h), 4px);
  gap: 1px;
  padding: 1px;
  border: 1px solid currentColor;
}
.badge.space .cell {
  background: currentColor;
  opacity: 0.5;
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
  /* only used while closing: the layout leaves has-drawer at once and the sheet that goes out falls into the auto
     column, where its max-content width (panels of the layout as wide as the window) would crush the list */
  width: min(720px, 0.55 * var(--screen-width));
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
/* narrow window */
@media (max-width: 1300px) {
  .layout {
    --list-width: 236px;
  }
  /* the longest values of the two labelled filters fit side by side only with tighter fields */
  .layout.has-drawer .form-field select,
  .layout.has-drawer .form-field :deep(.trigger) {
    gap: 6px;
    padding-inline: 4px;
  }
}
</style>
