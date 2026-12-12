<script setup lang="ts">
import { computed, ref, watch } from 'vue'
import {
  api,
  type CharacterInfo,
  type ItemRecord,
  type MoveDestination,
  type OccupiedCells,
  type StashInfo,
} from '../api'
import { t } from '../i18n'
import { prunePicks, togglePick } from '../selection'
import { store } from '../store'
import CharacterLayout from './CharacterLayout.vue'
import ItemGrid from './ItemGrid.vue'

/**
 * Panneau d'un propriétaire de l'onglet Transfert : on choisit un personnage ou un coffre partagé, et ses grilles
 * s'affichent (équipement, mercenaire, inventaire, coffre personnel et cube ; ou les onglets normaux du coffre).
 * Un objet se saisit pour être déposé ailleurs ; un clic le choisit pour « Déplacer vers… ». Le propriétaire est relu
 * à chaque changement des sauvegardes.
 */
const props = defineProps<{ characters: CharacterInfo[]; stashes: StashInfo[] }>()
const emit = defineEmits<{
  /** objet saisi */
  drag: [item: ItemRecord]
  /** objet survolé */
  hover: [item: ItemRecord]
  /** objets lus, à chaque lecture : aucun sans propriétaire ou si la lecture échoue */
  items: [items: ItemRecord[]]
  /** destination complète du dépôt */
  drop: [destination: MoveDestination]
}>()

const STASH_COLS = 10
const STASH_ROWS = 10

const owner = ref('')
const items = ref<ItemRecord[]>([])
const hidden = ref<OccupiedCells[]>([])
const loadError = ref<string | null>(null)

const character = computed(() => props.characters.find((c) => c.id === owner.value))
const stash = computed(() => props.stashes.find((s) => s.id === owner.value))

const ownerLabel = (o: { name: string; folder: string; archived: boolean }) =>
  o.archived ? t('itemMove.archivedOwner', { name: o.name, folder: o.folder }) : o.name

/** onglets normaux du coffre, vides compris */
const tabs = computed(() =>
  Array.from({ length: stash.value?.normalTabs ?? 0 }, (_, i) => {
    const key = `stash-tab-${i + 1}`
    return { key, label: t('stash.tabN', { n: i + 1 }), items: items.value.filter((r) => r.location === key) }
  }),
)

/**
 * lit le propriétaire choisi ; la sélection est vidée si l'un de ses objets choisis a disparu. Les objets lus sont
 * envoyés, même aucun (pas de propriétaire, lecture en échec)
 */
async function load() {
  items.value = []
  hidden.value = []
  loadError.value = null
  if (owner.value !== '')
    try {
      if (character.value) {
        const res = await api.character(character.value.folder, character.value.name)
        items.value = res.items
        hidden.value = res.hiddenCells
      } else items.value = await api.stash(owner.value)
      prunePicks(owner.value, items.value)
    } catch (e) {
      loadError.value = (e as Error).message
    }
  emit('items', items.value)
}

watch([owner, () => store.revision], load)

const drop = (target: Omit<MoveDestination, 'owner'>) => emit('drop', { owner: owner.value, ...target })
</script>

<template>
  <div class="owner-panel">
    <select v-model="owner" class="owner">
      <option value="">{{ t('itemMove.chooseOwner') }}</option>
      <optgroup :label="t('itemMove.characters')">
        <option v-for="c in characters" :key="c.id" :value="c.id">{{ ownerLabel(c) }}</option>
      </optgroup>
      <optgroup :label="t('itemMove.stashes')">
        <option v-for="s in stashes" :key="s.id" :value="s.id">{{ ownerLabel(s) }}</option>
      </optgroup>
    </select>
    <p v-if="loadError" class="load-error error-text">{{ loadError }}</p>
    <CharacterLayout
      v-else-if="character"
      :name="character.name"
      :items="items"
      :hidden="hidden"
      :has-mercenary="character.hasMercenary"
      movable
      @select="togglePick"
      @drag="emit('drag', $event)"
      @hover="emit('hover', $event)"
      @drop="drop"
    />
    <div v-else class="tabs">
      <section v-for="g in tabs" :key="g.key" class="panel">
        <div class="panel-title">{{ g.label }} <span class="faint">({{ g.items.length }})</span></div>
        <ItemGrid
          :items="g.items"
          :cols="STASH_COLS"
          :rows="STASH_ROWS"
          movable
          @select="togglePick"
          @drag="emit('drag', $event)"
          @hover="emit('hover', $event)"
          @drop="drop({ place: g.key, cell: $event })"
        />
      </section>
    </div>
  </div>
</template>

<style scoped>
.owner-panel {
  display: flex;
  flex-direction: column;
  gap: 10px;
  min-width: 0;
  /* le contenu reste dans sa moitié : les panneaux passent à la ligne, et défilent seulement si la moitié est plus
     étroite qu'un panneau */
  overflow-x: auto;
}
.owner {
  align-self: flex-start;
  max-width: 100%;
}
.load-error {
  margin: 0;
}
.tabs {
  display: flex;
  flex-wrap: wrap;
  gap: 12px 16px;
}
/* la disposition (personnage ou onglets) est centrée dans sa moitié, lignes repliées comprises ; `safe` la recale à
   gauche quand elle déborde, pour que le défilement horizontal en atteigne le bord gauche. La fiche personnage
   (CharacterLayout hors de ce panneau) n'est pas touchée */
.tabs,
.owner-panel :deep(.layout-panels) {
  justify-content: safe center;
}
/* largeur fixe, comme les grilles du personnage en glisser-déposer (10 cases de 34 px, plus le cadre du panneau,
   CharacterLayout) : tous les onglets ont la même taille de case, passent à la ligne sans rétrécir ni s'étirer */
.tabs .panel {
  flex: 0 0 calc(340px + var(--panel-frame));
}
.panel-title {
  font-size: 11.5px;
  text-transform: uppercase;
  letter-spacing: 0.08em;
  color: var(--muted);
  margin-bottom: 5px;
}
</style>
