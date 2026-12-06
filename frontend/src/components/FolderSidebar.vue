<script lang="ts">
/** valeur de sélection de l'entrée « Stash » (« : » est interdit dans un nom de dossier) */
export const STASH_VIEW = ':stash'
</script>

<script setup lang="ts">
import { ref } from 'vue'
import { api, type CharacterRef, type FolderInfo } from '../api'
import { confirmDialog, createFolderInteractive, moveCharacters, promptDialog } from '../dialogs'
import { changed, toast, toastError } from '../store'
import { t } from '../i18n'

const props = defineProps<{ folders: FolderInfo[]; selected: string; stashCount: number }>()
const emit = defineEmits<{ select: [folder: string] }>()

const dropTarget = ref<string | null>(null)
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
  <aside class="sidebar">
    <div class="section-title">{{ t('sidebar.title') }}</div>
    <ul>
      <template v-for="f in folders" :key="f.name">
      <li
        :class="{ active: selected === f.name, drop: dropTarget === f.name}"
        @click="emit('select', f.name)"
        @dragenter.prevent="onDragEnter(f.name, $event)"
        @dragover.prevent
        @dragleave="onDragLeave"
        @drop.prevent="onDrop(f.name, $event)"
      >
        <svg class="icon" viewBox="0 0 20 20" aria-hidden="true">
          <path v-if="f.active" d="M4 16 L15 5 M15 5 h-4 M15 5 v4 M16 16 L5 5 M5 5 h4 M5 5 v4" />
          <path v-else d="M2.5 5.5 h5 l1.5 1.8 h8.5 v8.2 h-15 z" />
        </svg>
        <span class="label">{{ f.label }}</span>
        <span class="count">{{ f.characterCount }}</span>
        <span v-if="!f.active" class="tools" @click.stop>
          <button class="ghost small" :title="t('folder.rename')" @click="rename(f)">✎</button>
          <button
            class="ghost small"
            :disabled="f.characterCount > 0"
            :title="f.characterCount > 0 ? t('folder.deleteOnlyEmpty') : t('folder.delete')"
            @click="remove(f)"
          >
            ✕
          </button>
        </span>
      </li>
      <li
        v-if="f.active"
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
    <button class="new" @click="createFolder">{{ t('sidebar.new') }}</button>
    <p class="hint faint" v-html="t('sidebar.hint')" />
  </aside>
</template>

<style scoped>
.sidebar {
  display: flex;
  flex-direction: column;
  gap: 8px;
  padding: 14px 10px;
  border-right: 1px solid var(--border);
  background: rgba(22, 19, 15, 0.7);
  min-width: 0;
}
.section-title {
  font-size: 11px;
  text-transform: uppercase;
  letter-spacing: 0.1em;
  color: var(--faint);
  padding: 0 8px;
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
  border-radius: 6px;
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
  background: #2e2419;
  color: var(--gold);
}
li.root {
  margin-bottom: 6px;
}
li.drop {
  border-color: var(--gold);
  background: rgba(212, 173, 98, 0.14);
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
