<script setup lang="ts">
import { ref } from 'vue'
import { api, EXPORT_FORMATS } from '../api'
import { useDropdown } from '../dropdown'
import { t } from '../i18n'

/**
 * "Full export" button of the Items tab and menu of the formats, under the button (like the list of SizeSelect).
 * Each format is a download link: the browser follows the URL and the backend names the file.
 * The export holds the whole inventory, whatever the search and the filters: the button is always active.
 */
const root = ref<HTMLElement | null>(null)
const { open, show, close } = useDropdown(root)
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
/* short label next to a field: always on one line */
.export {
  white-space: nowrap;
}
/* same list as the one of SizeSelect, aligned with the right edge of the button (end of the toolbar) */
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
  border-radius: var(--radius-float);
  box-shadow: 0 8px 24px rgba(0, 0, 0, 0.5);
}
.options a {
  display: block;
  padding: 5px 8px;
  border-radius: calc(var(--radius-float) - 4px);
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
