<script setup lang="ts">
import { api, type DescribedItem } from '../api'
import { t, tCount } from '../i18n'
import ItemTypeIcon from './ItemTypeIcon.vue'
import CopiesPanel from './CopiesPanel.vue'
import { useCopiesLoading } from '../copiesLoading'

/**
 * Tous les exemplaires de l'objet unique affiché, et où ils se trouvent (personnages et coffres, actifs et archivés).
 * Avec `readOnly` (fiche en lecture seule d'une copie de sauvegarde), les propriétaires en simple texte, sans lien.
 */
const props = defineProps<{ item: DescribedItem; itemId?: string; readOnly?: boolean }>()

const { info, loading } = useCopiesLoading(() => props.item.uniqueId, (id) => api.unique(id))
</script>

<template>
  <CopiesPanel
    v-if="item.uniqueId != null"
    class="unique-panel"
    :loading="loading"
    :info="info"
    :count="info ? tCount('unique.copies', info.owners.length, { n: info.owners.length }) : ''"
    :only="t('unique.only')"
    tone="unique"
    :item-id="itemId"
    :read-only="readOnly"
  >
    <ItemTypeIcon small :item="item" />
  </CopiesPanel>
</template>
