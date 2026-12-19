<script setup lang="ts">
import { ref, watch } from 'vue'
import { api, type ItemRecord } from '../api'
import { qualityClass } from '../store'
import { t } from '../i18n'
import { recordPlace } from '../ownerLabel'
import { noSaveInMode } from '../gameMode'
import ItemTypeIcon from './ItemTypeIcon.vue'

/**
 * Recherche d'objets à ajouter à une liste de favoris : le moteur de l'onglet Objets (première page), chaque
 * exemplaire d'un groupe sur sa ligne. La ligne entière est un bouton : un clic (ou Entrée, Espace) émet `pick` avec
 * l'exemplaire. `exclude` donne la raison de refuser un objet (ligne désactivée, la raison en bulle) ; par défaut, un
 * objet compact est refusé. `marked` donne la raison de marquer un objet (✓ suivi de la raison, en fin de ligne et en
 * bulle) : la ligne n'est pas grisée, mais son clic n'émet rien. `hover` émet l'exemplaire survolé ou pris par le
 * clavier, puis `null` quand il est quitté ou qu'une recherche part. Rien n'est conservé.
 */
const props = withDefaults(
  defineProps<{
    placeholder?: string
    exclude?: (record: ItemRecord) => string | null
    marked?: (record: ItemRecord) => string | null
  }>(),
  {
    placeholder: undefined,
    exclude: (record: ItemRecord) => (record.compact ? t('favourite.cannot') : null),
    marked: () => null,
  },
)
const emit = defineEmits<{ pick: [record: ItemRecord]; hover: [record: ItemRecord | null] }>()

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
  emit('hover', null)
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

const pickLabel = (r: ItemRecord) => props.exclude(r) ?? props.marked(r) ?? t('favourite.add')

/** une ligne marquée ne s'ajoute pas */
function pick(r: ItemRecord) {
  if (!props.marked(r)) emit('pick', r)
}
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
    <div v-else-if="searched && results.length === 0" class="empty faint">{{ noSaveInMode ?? t('items.none') }}</div>
    <ul v-else class="results">
      <li
        v-for="r in results"
        :key="r.id"
        class="result"
        @mouseenter="emit('hover', r)"
        @mouseleave="emit('hover', null)"
        @focusin="emit('hover', r)"
        @focusout="emit('hover', null)"
      >
        <button
          type="button"
          class="pick"
          :disabled="!!exclude(r)"
          :title="pickLabel(r)"
          :aria-disabled="marked(r) ? 'true' : undefined"
          @click="pick(r)"
        >
          <ItemTypeIcon :item="r.item" small />
          <span class="col-name">
            <span :class="qualityClass(r.item.quality, r.item.runeword, r.item.category)" class="item-name">{{ r.item.name }}</span>
            <span class="place faint small">{{ recordPlace(r) }}</span>
          </span>
          <span v-if="marked(r)" class="mark small"><span aria-hidden="true">✓</span> {{ marked(r) }}</span>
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
}
.result {
  border-bottom: 1px solid var(--border);
}
/* la ligne entière est le bouton, sans cadre ni fond propres (comme le bouton d'objet des lignes des fiches) */
.pick {
  display: flex;
  align-items: center;
  gap: 8px;
  width: 100%;
  padding: 3px 4px;
  border: none;
  border-radius: 0;
  background: transparent;
  text-align: left;
}
.pick:hover:not(:disabled, [aria-disabled='true']) {
  background: var(--panel-3);
}
/* objet déjà dans la liste : la ligne reste lisible, ✓ et la raison en fin de ligne, sans effet au clic */
.pick[aria-disabled='true'] {
  cursor: default;
}
.mark {
  flex: none;
  color: var(--gold);
  white-space: nowrap;
}
.col-name {
  display: flex;
  flex-direction: column;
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
.empty {
  padding: 6px 4px;
}
</style>
