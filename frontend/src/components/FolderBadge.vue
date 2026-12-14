<script setup lang="ts">
// Pastille qui nomme un dossier d'archive : le pictogramme de dossier, puis le texte (slot). Le `title` passe.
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
