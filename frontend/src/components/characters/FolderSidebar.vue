<script lang="ts">
/** selection values of the sub-entries of "Active characters" (":" is forbidden in a folder name) */
export const STASH_VIEW = ':stash'
export const PLAYED_VIEW = ':played'
export const MULES_VIEW = ':mules'
</script>

<script setup lang="ts">
import { ref } from 'vue'
import { api, type CharacterRef, type FolderInfo } from '../../api'
import { confirmDialog, createFolderInteractive, moveCharacters, promptDialog } from '../../dialogs'
import { changed, toast, toastError } from '../../store'
import { t } from '../../i18n'
import { ACTIVE_CHARACTERS_ICON } from '../../sharedIcons'
import FolderIcon from '../common/owner/FolderIcon.vue'
import ButtonIcon from '../common/ButtonIcon.vue'

const props = defineProps<{
  folders: FolderInfo[]
  selected: string
  stashCount: number
  /** active played characters / mules, null if no mule pattern is defined */
  kindCounts: { played: number; mules: number } | null
}>()
const emit = defineEmits<{ select: [folder: string] }>()

const dropTarget = ref<string | null>(null)

// foldable sub-entries of "Active characters", choice remembered in the browser
const FOLDED_KEY = 'd2r.sidebarFolded'
const folded = ref(localStorage.getItem(FOLDED_KEY) === '1')
function toggleFolded() {
  folded.value = !folded.value
  localStorage.setItem(FOLDED_KEY, folded.value ? '1' : '0')
}
/** "Active characters": a click anywhere on the entry shows it and folds / unfolds its sub-entries */
function onEntryClick(f: FolderInfo) {
  if (f.active) toggleFolded()
  emit('select', f.name)
}
const SUB_VIEWS = [STASH_VIEW, PLAYED_VIEW, MULES_VIEW]
/** the active entry is highlighted when one of its sub-entries, folded, is selected */
const isActiveEntry = (f: FolderInfo) =>
  props.selected === f.name || (f.active && folded.value && SUB_VIEWS.includes(props.selected))
let dragDepth = 0

function onDragEnter(folder: string, e: DragEvent) {
  if (!e.dataTransfer?.types.includes('application/x-d2r-characters')) return
  dragDepth++
  dropTarget.value = folder
}

function onDragLeave() {
  dragDepth = Math.max(0, dragDepth - 1)
  if (dragDepth === 0) dropTarget.value = null
}

async function onDrop(folder: string, e: DragEvent) {
  dragDepth = 0
  dropTarget.value = null
  const raw = e.dataTransfer?.getData('application/x-d2r-characters')
  if (!raw) return
  const refs = JSON.parse(raw) as CharacterRef[]
  await moveCharacters(refs, folder)
}

async function createFolder() {
  const name = await createFolderInteractive()
  if (name) emit('select', name)
}

async function rename(f: FolderInfo) {
  const newName = await promptDialog(t('folder.renameTitle'), '', f.name, t('folder.rename'))
  if (!newName || newName.trim() === f.name) return
  try {
    await api.renameFolder(f.name, newName.trim())
    toast(t('folder.renamed', { name: newName.trim() }))
    if (props.selected === f.name) emit('select', newName.trim())
    changed()
  } catch (e) {
    toastError(e)
  }
}

async function remove(f: FolderInfo) {
  const ok = await confirmDialog(t('folder.deleteTitle'), t('folder.deleteText', { name: f.name }), t('folder.delete'), true)
  if (!ok) return
  try {
    await api.deleteFolder(f.name)
    toast(t('folder.deleted', { name: f.name }))
    if (props.selected === f.name) emit('select', '')
    changed()
  } catch (e) {
    toastError(e)
  }
}
</script>

<template>
  <aside class="sidebar window side">
    <div class="window-title">{{ t('sidebar.title') }}</div>
    <div class="window-body">
      <ul>
        <template v-for="f in folders" :key="f.name">
        <li
          :class="{ active: isActiveEntry(f), drop: dropTarget === f.name }"
          :aria-expanded="f.active ? !folded : undefined"
          @click="onEntryClick(f)"
          @dragenter.prevent="onDragEnter(f.name, $event)"
          @dragover.prevent
          @dragleave="onDragLeave"
          @drop.prevent="onDrop(f.name, $event)"
        >
          <svg v-if="f.active" class="icon" viewBox="0 0 20 20" aria-hidden="true">
            <path :d="ACTIVE_CHARACTERS_ICON" />
          </svg>
          <FolderIcon v-else class="icon" />
          <span class="label">{{ f.label }}</span>
          <span v-if="f.active" class="fold" :class="{ folded }" :title="folded ? t('sidebar.expand') : t('sidebar.collapse')">▾</span>
          <span class="count">{{ f.characterCount }}</span>
          <span v-if="!f.active" class="tools" @click.stop>
            <button class="ghost small" :title="t('folder.rename')" @click="rename(f)">✎</button>
            <button
              class="ghost small"
              :disabled="f.characterCount > 0 || f.holdsOtherModes"
              :title="
                f.characterCount > 0
                  ? t('folder.deleteOnlyEmpty')
                  : f.holdsOtherModes
                    ? t('folder.deleteOtherModes')
                    : t('folder.delete')
              "
              @click="remove(f)"
            >
              ✕
            </button>
          </span>
        </li>
        <template v-if="f.active && kindCounts && !folded">
          <li
            v-for="k in [
              { view: PLAYED_VIEW, label: t('chars.played'), count: kindCounts.played },
              { view: MULES_VIEW, label: t('chars.mules'), count: kindCounts.mules },
            ]"
            :key="k.view"
            class="sub-entry"
            :class="{ active: selected === k.view, drop: dropTarget === k.view }"
            @click="emit('select', k.view)"
            @dragenter.prevent="onDragEnter(k.view, $event)"
            @dragover.prevent
            @dragleave="onDragLeave"
            @drop.prevent="onDrop(f.name, $event)"
          >
            <svg class="icon" viewBox="0 0 20 20" aria-hidden="true">
              <path v-if="k.view === PLAYED_VIEW" d="M10 3.5 a3 3 0 1 1 0 6 a3 3 0 1 1 0 -6 Z M4 16.5 C4 12.5 6.5 11 10 11 C13.5 11 16 12.5 16 16.5 Z" />
              <path v-else d="M3.5 7.5 h13 v8.5 h-13 Z M3.5 7.5 L6 4 h8 l2.5 3.5 M8 10.5 h4" />
            </svg>
            <span class="label">{{ k.label }}</span>
            <span class="count">{{ k.count }}</span>
          </li>
        </template>
        <li
          v-if="f.active && !folded"
          class="sub-entry root"
          :class="{ active: selected === STASH_VIEW }"
          @click="emit('select', STASH_VIEW)"
        >
          <svg class="icon" viewBox="0 0 20 20" aria-hidden="true">
            <path d="M3 9 C3 5.5 6 4.5 10 4.5 C14 4.5 17 5.5 17 9 Z M3 9 h14 v6.5 h-14 Z M9 8 h2 v3 h-2 Z" />
          </svg>
          <span class="label">{{ t('stash.tab') }}</span>
          <span class="count">{{ stashCount }}</span>
        </li>
        </template>
      </ul>
      <button class="new" @click="createFolder">
        <ButtonIcon name="newFolder" />
        {{ t('sidebar.new') }}
      </button>
      <p class="hint faint" v-html="t('sidebar.hint')" />
    </div>
  </aside>
</template>

<style scoped>
/* many folders: the menu scrolls on its own, within the height of the tab */
.window-body {
  display: flex;
  flex-direction: column;
  gap: 8px;
  padding: 12px 6px;
}
ul {
  list-style: none;
  margin: 0;
  padding: 0;
  display: flex;
  flex-direction: column;
  gap: 2px;
}
li {
  display: flex;
  align-items: center;
  gap: 8px;
  padding: 7px 8px;
  border-radius: var(--radius);
  cursor: pointer;
  border: 1px dashed transparent;
  transition:
    background 0.12s,
    border-color 0.12s;
}
li:hover {
  background: var(--panel-3);
}
li.active {
  background: var(--panel-2);
  color: var(--gold);
}
/* gold bar of the selected entry (--selection-bar), like the one of the open favourite list (FavouriteLists). The border of the
   entry draws its first pixel: the bar touches the edge and the text does not move. A drop target keeps its dashed
   frame alone */
li.active:not(.drop) {
  border-left: 1px solid var(--gold);
  box-shadow: inset calc(var(--selection-bar) - 1px) 0 0 var(--gold);
}
li.root {
  margin-bottom: 6px;
}
li.drop {
  border-color: var(--gold);
  background: color-mix(in srgb, var(--gold) 14%, transparent);
}
.fold {
  display: inline-block;
  padding: 0 4px;
  line-height: 1;
  font-size: 13px;
  color: var(--faint);
  transition: transform 0.15s;
}
.fold.folded {
  transform: rotate(-90deg);
}
.sub-entry {
  padding-left: 22px;
}
.icon {
  width: 18px;
  height: 18px;
  flex: none;
  fill: none;
  stroke: currentColor;
  stroke-width: 1.5;
  stroke-linejoin: round;
  stroke-linecap: round;
  opacity: 0.85;
}
.label {
  flex: 1;
  min-width: 0;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}
.count {
  font-size: 12px;
  color: var(--muted);
}
.tools {
  display: none;
}
li:hover .tools {
  display: inline-flex;
}
li:hover .count {
  display: none;
}
.new {
  margin-top: 6px;
}
.hint {
  font-size: 12px;
  padding: 0 6px;
  margin: 6px 0 0;
}
</style>
