<script setup lang="ts">
// Badge that names an archive folder: the folder icon, then the text (slot). The `title` is passed on.
import FolderIcon from './FolderIcon.vue'
</script>

<template>
  <span class="badge archived"><FolderIcon class="folder-icon" /><slot /></span>
</template>

<style scoped>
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
