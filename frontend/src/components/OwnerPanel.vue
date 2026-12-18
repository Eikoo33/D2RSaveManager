<script setup lang="ts">
import { computed, ref, watch } from 'vue'
import {
  api,
  type CarryConflict,
  type CharacterInfo,
  type GridSize,
  type ItemRecord,
  type MoveDestination,
  type OccupiedCells,
  type StashInfo,
} from '../api'
import { t } from '../i18n'
import { ownerLabel } from '../ownerLabel'
import { prunePicks, togglePick } from '../selection'
import { isMule, store } from '../store'
import CarryConflicts from './CarryConflicts.vue'
import CharacterLayout from './CharacterLayout.vue'
import ItemGrid from './ItemGrid.vue'
import { unservedCells } from '../hiddenItems'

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
  /** objets lus, objets cachés compris, à chaque lecture : aucun sans propriétaire ou si la lecture échoue */
  items: [items: ItemRecord[]]
  /** destination complète du dépôt */
  drop: [destination: MoveDestination]
}>()

/** onglet normal d'un coffre partagé : 10 × 10 (le coffre personnel d'un personnage suit `personalStashSize`) */
const STASH_COLS = 10
const STASH_ROWS = 10

const owner = ref('')
const items = ref<ItemRecord[]>([])
const hidden = ref<OccupiedCells[]>([])
/** taille du coffre personnel du personnage lu (6 × 4 en Classique) ; null pour un coffre partagé ou avant lecture */
const personalStashSize = ref<GridSize | null>(null)
/** objets cachés du personnage ou du coffre : dessinés, choisis et saisis comme des objets, jamais comptés */
const hiddenItems = ref<ItemRecord[]>([])
/** groupes « un seul par inventaire » que l'inventaire du personnage contient plusieurs fois */
const carryConflicts = ref<CarryConflict[]>([])
const loadError = ref<string | null>(null)
/** résultat d'une lecture : objets, cases et objets cachés, objets en double, ou message d'échec */
interface Reading {
  items: ItemRecord[]
  stashSize: GridSize | null
  hidden: OccupiedCells[]
  hiddenItems: ItemRecord[]
  conflicts: CarryConflict[]
  error: string | null
}

const character = computed(() => props.characters.find((c) => c.id === owner.value))
const stash = computed(() => props.stashes.find((s) => s.id === owner.value))

/**
 * listes de propriétaires, côte à côte : personnages actifs, mules, coffres partagés, chacune avec son invite. Une
 * liste vide n'est pas affichée ; seule celle du propriétaire choisi le montre, les autres restent sur leur invite
 */
const lists = computed(() =>
  [
    { key: 'active', prompt: t('itemMove.chooseActive'), owners: props.characters.filter((c) => !isMule(c.name)) },
    { key: 'mules', prompt: t('itemMove.chooseMule'), owners: props.characters.filter((c) => isMule(c.name)) },
  ]
    .filter((l) => l.owners.length > 0)
    .map((l) => ({ ...l, value: l.owners.some((o) => o.id === owner.value) ? owner.value : '' })),
)

/** onglets normaux du coffre, vides compris, avec leurs objets cachés et les cases cachées sans objet servi */
const tabs = computed(() =>
  Array.from({ length: stash.value?.normalTabs ?? 0 }, (_, i) => {
    const key = `stash-tab-${i + 1}`
    const inTab = (r: { location: string }) => r.location === key
    return {
      key,
      label: t('stash.tabN', { n: i + 1 }),
      items: items.value.filter(inTab),
      hiddenItems: hiddenItems.value.filter(inTab),
      hidden: unservedCells(hidden.value, hiddenItems.value).filter(inTab),
    }
  }),
)

/** propriétaire dont les grilles sont affichées, et numéro de la dernière lecture lancée */
let shownOwner = ''
let lastRead = 0

/**
 * lit le propriétaire choisi ; la sélection est vidée si l'un de ses objets choisis a disparu. Les objets lus sont
 * envoyés, même aucun (pas de propriétaire, lecture en échec). Un autre propriétaire vide aussitôt les grilles ; une
 * relecture du même les garde jusqu'à la réponse (pas de clignotement après un déplacement). Seule la réponse de la
 * dernière lecture lancée compte : une réponse tardive (propriétaire changé, relecture plus récente) est ignorée
 */
async function load() {
  const read = ++lastRead
  const id = owner.value
  if (id !== shownOwner) {
    shownOwner = id
    items.value = []
    personalStashSize.value = null
    hidden.value = []
    hiddenItems.value = []
    carryConflicts.value = []
    loadError.value = null
  }
  // sans propriétaire : aucun objet
  let next: Reading = { items: [], stashSize: null, hidden: [], hiddenItems: [], conflicts: [], error: null }
  if (id !== '')
    try {
      const res = character.value
        ? await api.character(character.value.folder, character.value.name)
        : { ...(await api.stash(id)), inventoryCarryConflicts: [], personalStashSize: null }
      next = {
        items: res.items,
        stashSize: res.personalStashSize,
        hidden: res.hiddenCells,
        hiddenItems: res.hiddenItems,
        conflicts: res.inventoryCarryConflicts,
        error: null,
      }
    } catch (e) {
      next = { items: [], stashSize: null, hidden: [], hiddenItems: [], conflicts: [], error: (e as Error).message }
    }
  if (read !== lastRead) return
  if (next.error === null) prunePicks(id, [...next.items, ...next.hiddenItems])
  items.value = next.items
  personalStashSize.value = next.stashSize
  hidden.value = next.hidden
  hiddenItems.value = next.hiddenItems
  carryConflicts.value = next.conflicts
  loadError.value = next.error
  emit('items', [...items.value, ...hiddenItems.value])
}

watch([owner, () => store.revision], load)

const drop = (target: Omit<MoveDestination, 'owner'>) => emit('drop', { owner: owner.value, ...target })
</script>

<template>
  <div class="owner-panel">
    <div class="owners">
      <select
        v-for="l in lists"
        :key="l.key"
        class="owner"
        :class="{ unset: l.value === '' }"
        :value="l.value"
        @change="owner = ($event.target as HTMLSelectElement).value"
      >
        <option value="">{{ l.prompt }}</option>
        <option v-for="o in l.owners" :key="o.id" :value="o.id">{{ ownerLabel(o) }}</option>
      </select>
      <!-- coffres partagés du mode affiché (un en pratique, aucun en Classique) : un bouton à leur nom -->
      <button
        v-for="s in stashes"
        :key="s.id"
        type="button"
        class="stash-owner"
        :class="{ on: owner === s.id }"
        :aria-pressed="owner === s.id"
        @click="owner = s.id"
      >
        {{ s.name }}
      </button>
    </div>
    <!-- objets en double d'un personnage : jamais avec un message d'échec (lecture réussie seulement) -->
    <CarryConflicts :conflicts="carryConflicts" :items="items" />
    <p v-if="loadError" class="load-error error-text">{{ loadError }}</p>
    <CharacterLayout
      v-else-if="character"
      :name="character.name"
      :items="items"
      :personal-stash-size="personalStashSize"
      :hidden="hidden"
      :hidden-items="hiddenItems"
      :has-mercenary="character.hasMercenary"
      movable
      :owner="owner"
      @select="togglePick"
      @drag="emit('drag', $event)"
      @hover="emit('hover', $event)"
      @drop="drop"
    />
    <div v-else class="tabs">
      <section v-for="g in tabs" :key="g.key" class="panel">
        <div class="panel-title">{{ g.label }} <span class="faint">({{ g.items.length }})</span></div>
        <ItemGrid
          :items="[...g.items, ...g.hiddenItems]"
          :cols="STASH_COLS"
          :rows="STASH_ROWS"
          :hidden="g.hidden"
          movable
          :owner="owner"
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
/* les listes se partagent la largeur de la ligne */
.owners {
  display: flex;
  gap: 8px;
}
.owner {
  flex: 1 1 0;
  min-width: 0;
}
/* une liste sur son invite est en gris ; ses options restent dans la couleur du texte */
.owner.unset {
  color: var(--muted);
}
.owner option {
  color: var(--text);
}
/* bouton d'un coffre partagé : à sa largeur, après les listes ; choisi, en or comme un onglet actif */
.stash-owner {
  flex: none;
  white-space: nowrap;
  color: var(--muted);
}
.stash-owner.on {
  color: var(--gold);
  border-color: var(--gold-dim);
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
</style>
