<script setup lang="ts">
import { ref, watch } from 'vue'
import { api, type DescribedItem, type UniqueInfo } from '../api'
import { store, toastError } from '../store'
import { t } from '../i18n'
import ItemTypeIcon from './ItemTypeIcon.vue'
import CopiesPanel from './CopiesPanel.vue'

/**
 * Tous les exemplaires de l'objet unique affiché, et où ils se trouvent (personnages et coffres, actifs et archivés).
 * Avec `readOnly` (fiche en lecture seule d'une copie de sauvegarde), les propriétaires en simple texte, sans lien.
 */
const props = defineProps<{ item: DescribedItem; itemId?: string; readOnly?: boolean }>()

const info = ref<UniqueInfo | null>(null)
const loading = ref(false)

async function load() {
  const id = props.item.uniqueId
  info.value = null
  if (id == null) return
  loading.value = true
  try {
    const res = await api.unique(id)
    if (props.item.uniqueId === id) info.value = res
  } catch (e) {
    toastError(e)
  } finally {
    loading.value = false
  }
}
watch(() => [props.item.uniqueId, store.revision], load, { immediate: true })
</script>

<template>
  <CopiesPanel
    v-if="item.uniqueId != null"
    class="unique-panel"
    :loading="loading"
    :info="info"
    :count="info ? t('unique.copies', { n: info.owners.length }) : ''"
    :only="t('unique.only')"
    tone="unique"
    :item-id="itemId"
    :read-only="readOnly"
  >
    <ItemTypeIcon small :item="item" />
  </CopiesPanel>
</template>
