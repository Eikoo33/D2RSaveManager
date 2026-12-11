<script setup lang="ts">
import { onBeforeUnmount, ref } from 'vue'
import { api, EXPORT_FORMATS } from '../api'
import { t } from '../i18n'

/**
 * Bouton « Export complet » (« Full export ») de l'onglet Objets et menu des formats, sous le bouton (comme la liste de SizeSelect).
 * Chaque format est un lien de téléchargement : le navigateur suit l'URL et le backend nomme le fichier.
 * L'export contient tout l'inventaire, quels que soient la recherche et les filtres : le bouton est toujours actif.
 */
const open = ref(false)
const root = ref<HTMLElement | null>(null)

function onOutside(e: MouseEvent) {
  if (!root.value!.contains(e.target as Node)) close()
}
function show() {
  open.value = true
  document.addEventListener('mousedown', onOutside)
}
function close() {
  open.value = false
  document.removeEventListener('mousedown', onOutside)
}
onBeforeUnmount(close)
</script>

<template>
  <span ref="root" class="export-menu" @keydown.esc="close">
    <button
      type="button"
      class="export"
      :title="t('items.exportHint')"
      aria-haspopup="menu"
      :aria-expanded="open"
      @click="open ? close() : show()"
    >
      {{ t('items.export') }}
    </button>
    <ul v-if="open" class="options" role="menu">
      <li v-for="f in EXPORT_FORMATS" :key="f" role="none">
        <a role="menuitem" :href="api.exportUrl(f)" download @click="close">{{ t(`items.exportFormat.${f}`) }}</a>
      </li>
    </ul>
  </span>
</template>

<style scoped>
.export-menu {
  position: relative;
  display: inline-flex;
}
/* libellé court à côté d'un champ : toujours sur une ligne */
.export {
  white-space: nowrap;
}
/* même liste que celle de SizeSelect, alignée sur le bord droit du bouton (fin de la barre d'outils) */
.options {
  position: absolute;
  top: calc(100% + 4px);
  right: 0;
  z-index: 30;
  min-width: 100%;
  margin: 0;
  padding: 4px;
  list-style: none;
  background: var(--panel);
  border: 1px solid var(--border-strong);
  border-radius: 6px;
  box-shadow: 0 8px 24px rgba(0, 0, 0, 0.5);
}
.options a {
  display: block;
  padding: 5px 8px;
  border-radius: 4px;
  white-space: nowrap;
  color: inherit;
  text-decoration: none;
}
.options a:hover,
.options a:focus-visible {
  background: var(--panel-3);
  outline: none;
}
</style>
