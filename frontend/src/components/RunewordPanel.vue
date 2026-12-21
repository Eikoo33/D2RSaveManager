<script setup lang="ts">
import { api, type DescribedItem } from '../api'
import { t, tCount } from '../i18n'
import ItemTypeIcon from './ItemTypeIcon.vue'
import CopiesPanel from './CopiesPanel.vue'
import { useCopiesLoading } from '../copiesLoading'

/**
 * Tous les exemplaires du mot runique affiché dont la base est de la même famille (arme, armure, heaume, bouclier), et
 * où ils se trouvent. Avec `readOnly`, les propriétaires en simple texte, sans lien.
 */
const props = defineProps<{ item: DescribedItem; itemId?: string; readOnly?: boolean }>()

/** le mot runique et la famille de sa base : une réponse pour un autre couple est périmée */
const { info, loading } = useCopiesLoading(
  () => (props.item.runeword ? `${props.item.name}\n${props.item.category}` : null),
  () => api.runeword(props.item.name, props.item.category),
)
</script>

<template>
  <CopiesPanel
    v-if="item.runeword"
    class="runeword-panel"
    :loading="loading"
    :info="info"
    :count="
      info ? tCount('runeword.copies', info.owners.length, { category: info.categoryLabel, n: info.owners.length }) : ''
    "
    :only="t('runeword.only')"
    tone="runeword"
    :item-id="itemId"
    :read-only="readOnly"
  >
    <ItemTypeIcon small :item="item" />
  </CopiesPanel>
</template>
