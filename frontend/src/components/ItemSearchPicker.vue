<script setup lang="ts">
import { ref, watch } from 'vue'
import { api, type ItemRecord } from '../api'
import { useDropdown } from '../dropdown'
import { qualityClass } from '../store'
import { t } from '../i18n'
import { recordPlace } from '../ownerLabel'
import ItemTypeIcon from './ItemTypeIcon.vue'

/**
 * Recherche d'objets à ajouter à des listes de favoris : le moteur de l'onglet Objets (première page), chaque
 * exemplaire d'un groupe sur sa ligne. La ligne entière est un bouton : un clic ouvre sous elle le menu du parent (slot
 * `menu`, qui reçoit l'exemplaire `record` et `close`), un second clic le ferme ; il se ferme aussi par Échap (le
 * clavier revient à la ligne), par un clic hors des résultats et à chaque nouvelle recherche. `exclude` donne la raison
 * de refuser un objet (bulle de la ligne désactivée) ; par défaut, un objet compact est refusé. `hover` émet
 * l'exemplaire survolé ou pris par le clavier, puis `null` quand il est quitté ou qu'une recherche part. Rien n'est
 * conservé.
 */
const props = withDefaults(
  defineProps<{
    placeholder?: string
    exclude?: (record: ItemRecord) => string | null
  }>(),
  { placeholder: undefined, exclude: (record: ItemRecord) => (record.compact ? t('favourite.cannot') : null) },
)
const emit = defineEmits<{ hover: [record: ItemRecord | null] }>()

const PAGE_SIZE = 20

const q = ref('')
const results = ref<ItemRecord[]>([])
/** une recherche a répondu pour le texte saisi (« aucun résultat » n'a de sens qu'après) */
const searched = ref(false)
const error = ref('')
let requestId = 0
let timer: number | undefined

/** liste des résultats : un clic hors d'elle ferme le menu */
const list = ref<HTMLElement | null>(null)
const dropdown = useDropdown(list)
/** id de l'exemplaire dont le menu est ouvert */
const openId = ref<string | null>(null)

async function search() {
  const id = ++requestId
  const text = q.value.trim()
  error.value = ''
  results.value = []
  searched.value = false
  dropdown.close()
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

const pickLabel = (r: ItemRecord) => props.exclude(r) ?? t('favourite.add')
const isOpen = (r: ItemRecord) => dropdown.open.value && openId.value === r.id

function toggle(r: ItemRecord) {
  if (isOpen(r)) return dropdown.close()
  openId.value = r.id
  dropdown.show()
}
/** Échap dans le menu : il se ferme et le clavier revient à sa ligne */
function escape(e: KeyboardEvent) {
  dropdown.close()
  ;(e.currentTarget as HTMLElement).querySelector('button')!.focus()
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
    <div v-else-if="searched && results.length === 0" class="empty faint">{{ t('items.none') }}</div>
    <ul v-else ref="list" class="results">
      <li
        v-for="r in results"
        :key="r.id"
        class="result"
        @mouseenter="emit('hover', r)"
        @mouseleave="emit('hover', null)"
        @focusin="emit('hover', r)"
        @focusout="emit('hover', null)"
        @keydown.esc="escape"
      >
        <button
          type="button"
          class="pick"
          :disabled="!!exclude(r)"
          :title="pickLabel(r)"
          aria-haspopup="menu"
          :aria-expanded="isOpen(r)"
          @click="toggle(r)"
        >
          <ItemTypeIcon :item="r.item" small />
          <span class="col-name">
            <span :class="qualityClass(r.item.quality, r.item.runeword)" class="item-name">{{ r.item.name }}</span>
            <span class="place faint small">{{ recordPlace(r) }}</span>
          </span>
        </button>
        <slot v-if="isOpen(r)" name="menu" :record="r" :close="dropdown.close" />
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
/* pas de défilement propre : le menu d'une ligne déborde des résultats sans les faire défiler */
.results {
  list-style: none;
  margin: 0;
  padding: 0;
}
/* une ligne porte le menu de sa ligne, posé sous elle */
.result {
  position: relative;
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
.pick:hover:not(:disabled),
.pick[aria-expanded='true'] {
  background: var(--panel-3);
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
