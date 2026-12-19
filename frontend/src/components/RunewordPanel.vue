<script setup lang="ts">
import { ref, watch } from 'vue'
import { api, type DescribedItem, type RunewordInfo } from '../api'
import { store, toastError } from '../store'
import { t } from '../i18n'
import ItemTypeIcon from './ItemTypeIcon.vue'
import CopiesPanel from './CopiesPanel.vue'

/**
 * Tous les exemplaires du mot runique affiché dont la base est de la même famille (arme, armure, heaume, bouclier), et
 * où ils se trouvent. Avec `readOnly`, les propriétaires en simple texte, sans lien.
 */
const props = defineProps<{ item: DescribedItem; itemId?: string; readOnly?: boolean }>()

const info = ref<RunewordInfo | null>(null)
const loading = ref(false)

/** le mot runique et la famille de sa base : une réponse pour un autre couple est périmée */
const target = () => `${props.item.name}\n${props.item.category}`

async function load() {
  info.value = null
  if (!props.item.runeword) return
  const asked = target()
  loading.value = true
  try {
    const res = await api.runeword(props.item.name, props.item.category)
    if (target() === asked) info.value = res
  } catch (e) {
    toastError(e)
  } finally {
    loading.value = false
  }
}
watch(() => [props.item.runeword, props.item.name, props.item.category, store.revision], load, { immediate: true })
</script>

<template>
  <CopiesPanel
    v-if="item.runeword"
    class="runeword-panel"
    :loading="loading"
    :info="info"
    :count="info ? t('runeword.copies', { category: info.categoryLabel, n: info.owners.length }) : ''"
    :only="t('runeword.only')"
    tone="runeword"
    :item-id="itemId"
    :read-only="readOnly"
  >
    <ItemTypeIcon small :item="item" />
  </CopiesPanel>
</template>
