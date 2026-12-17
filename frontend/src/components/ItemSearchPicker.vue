<script setup lang="ts">
import { ref, watch } from 'vue'
import { api, type ItemRecord } from '../api'
import { qualityClass } from '../store'
import { t } from '../i18n'
import { recordPlace } from '../ownerLabel'
import ItemTypeIcon from './ItemTypeIcon.vue'

/**
 * Recherche d'objets à ajouter à une liste de favoris : le moteur de l'onglet Objets (première page), chaque exemplaire
 * d'un groupe sur sa ligne, avec un bouton + qui émet `pick`. `exclude` donne la raison de refuser un objet (bulle du
 * + désactivé) ; par défaut, un objet compact est refusé. Rien n'est conservé.
 */
const props = withDefaults(
  defineProps<{
    placeholder?: string
    exclude?: (record: ItemRecord) => string | null
  }>(),
  { placeholder: undefined, exclude: (record: ItemRecord) => (record.compact ? t('favourite.cannot') : null) },
)
const emit = defineEmits<{ pick: [record: ItemRecord] }>()

const PAGE_SIZE = 20

const q = ref('')
const results = ref<ItemRecord[]>([])
/** une recherche a répondu pour le texte saisi (« aucun résultat » n'a de sens qu'après) */
const searched = ref(false)
const error = ref('')
let requestId = 0
let timer: number | undefined

async function search() {
  const id = ++requestId
  const text = q.value.trim()
  error.value = ''
  results.value = []
  searched.value = false
  if (!text) return
  try {
    const page = await api.items({ q: text, page: 0, size: PAGE_SIZE })
    if (id !== requestId) return
    results.value = page.entries.flatMap((g) => g.items)
    searched.value = true
  } catch (e) {
    if (id === requestId) error.value = (e as Error).message
  }
}

watch(q, () => {
  clearTimeout(timer)
  timer = window.setTimeout(() => search(), 220)
})

const addLabel = (r: ItemRecord) => props.exclude(r) ?? t('itemPicker.add')
</script>

<template>
  <div class="item-picker">
    <input
      v-model="q"
      type="search"
      :placeholder="placeholder ?? t('items.search')"
      :aria-label="t('items.searchLabel')"
    />
    <div v-if="error" class="error-text">{{ error }}</div>
    <div v-else-if="searched && results.length === 0" class="empty faint">{{ t('items.none') }}</div>
    <ul v-else class="results">
      <li v-for="r in results" :key="r.id" class="result">
        <ItemTypeIcon :item="r.item" small />
        <div class="col-name">
          <div :class="qualityClass(r.item.quality, r.item.runeword)" class="item-name">{{ r.item.name }}</div>
          <div class="place faint small">{{ recordPlace(r) }}</div>
        </div>
        <button
          type="button"
          class="ghost add"
          :disabled="!!exclude(r)"
          :title="addLabel(r)"
          :aria-label="addLabel(r)"
          @click="emit('pick', r)"
        >
          +
        </button>
      </li>
    </ul>
  </div>
</template>

<style scoped>
.item-picker {
  display: flex;
  flex-direction: column;
  gap: 6px;
  min-height: 0;
}
input {
  width: 100%;
}
.results {
  list-style: none;
  margin: 0;
  padding: 0;
  overflow-y: auto;
}
.result {
  display: flex;
  align-items: center;
  gap: 8px;
  padding: 3px 4px;
  border-bottom: 1px solid var(--border);
}
.col-name {
  flex: 1;
  min-width: 0;
}
.item-name {
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}
.small {
  font-size: 11.5px;
}
.add {
  flex: none;
  font-size: 16px;
  line-height: 1;
}
.empty {
  padding: 6px 4px;
}
</style>
