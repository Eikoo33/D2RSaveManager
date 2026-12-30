<script setup lang="ts">
import { computed } from 'vue'
import { t } from '../../../i18n'
import FolderIcon from './FolderIcon.vue'

/**
 * Badge of an archive folder: the folder icon, then its text. With `folder`, the name of the folder alone, and the
 * sentence "Archived in …" on hover and for a screen reader. Otherwise the slot, and the `title` given by the parent.
 */
const props = defineProps<{ folder?: string }>()

const sentence = computed(() => (props.folder ? t('items.archivedIn', { folder: props.folder }) : undefined))
</script>

<template>
  <span class="badge archived" :title="sentence">
    <FolderIcon class="folder-icon" />
    <span class="folder-name" :aria-hidden="folder ? true : undefined"><slot>{{ folder }}</slot></span>
    <span v-if="folder" class="sr-only">{{ sentence }}</span>
  </span>
</template>

<style scoped>
/* never wider than its place. The sentence for a screen reader, out of the flow, stays with it when a list scrolls */
.badge {
  position: relative;
  box-sizing: border-box;
  max-width: 100%;
}
.folder-name {
  overflow: hidden;
  text-overflow: ellipsis;
}
.folder-icon {
  width: 1em;
  height: 1em;
  flex: none;
  fill: none;
  stroke: currentColor;
  stroke-width: 1.5;
  stroke-linejoin: round;
}
</style>
