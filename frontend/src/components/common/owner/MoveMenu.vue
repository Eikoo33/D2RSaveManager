<script setup lang="ts">
import { computed } from 'vue'
import type { CharacterRef, FolderInfo } from '../../../api'
import { createFolderInteractive, moveCharacters } from '../../../dialogs'
import { t } from '../../../i18n'

const props = defineProps<{ refs: CharacterRef[]; folders: FolderInfo[]; label?: string }>()
const emit = defineEmits<{ moved: [] }>()

const sources = computed(() => new Set(props.refs.map((r) => r.folder)))
const targets = computed(() => props.folders.filter((f) => !(sources.value.size === 1 && sources.value.has(f.name))))

async function onChange(e: Event) {
  const select = e.target as HTMLSelectElement
  const value = select.value
  select.value = ''
  if (value === '') return
  let target = value === '__root__' ? '' : value
  if (value === '__new__') {
    const created = await createFolderInteractive()
    if (!created) return
    target = created
  }
  if (await moveCharacters(props.refs, target)) emit('moved')
}
</script>

<template>
  <select class="move" :disabled="refs.length === 0" @change="onChange" @click.stop>
    <option value="">{{ label ?? t('move.to') }}</option>
    <option v-for="f in targets" :key="f.name" :value="f.active ? '__root__' : f.name">
      {{ f.active ? t('move.restoreOption') : t('move.folderOption', { name: f.name }) }}
    </option>
    <option value="__new__">{{ t('move.newFolder') }}</option>
  </select>
</template>

<style scoped>
.move {
  max-width: 220px;
  cursor: pointer;
}
</style>
