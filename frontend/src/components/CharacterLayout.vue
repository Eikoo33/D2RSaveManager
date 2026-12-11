<script setup lang="ts">
import { computed, ref } from 'vue'
import type { ItemRecord, MoveDestination, OccupiedCells } from '../api'
import { t } from '../i18n'
import ItemGrid from './ItemGrid.vue'
import EquipmentDoll, { type DollSlot } from './EquipmentDoll.vue'
import type { Spot } from '../freeSpace'

/**
 * Disposition des objets d'un personnage, comme dans le jeu : équipement (poupée), équipement du mercenaire,
 * inventaire (10 × 4) et coffre personnel (10 × 10). Un clic sur un objet le sélectionne.
 */
const props = defineProps<{
  items: ItemRecord[]
  hidden?: OccupiedCells[]
  selectedId?: string | null
  /** masque les poupées d'équipement, personnage et mercenaire (mules : seuls l'inventaire et le coffre comptent) */
  hideEquipment?: boolean
  /** affiche la poupée du mercenaire, même vide (le personnage a un mercenaire) */
  hasMercenary?: boolean
  /** emplacements libres à montrer en vert (survol d'une taille dans le bandeau de place libre) */
  highlight?: Spot[]
  /** glisser-déposer (onglet Transfert) : objets déplaçables, cases et emplacements où déposer */
  movable?: boolean
  /** affiche aussi le cube horadrique (3 × 4) */
  showCube?: boolean
}>()
const emit = defineEmits<{
  select: [item: ItemRecord]
  /** objet saisi */
  drag: [item: ItemRecord]
  /** place où l'objet est déposé : emplacement d'équipement ou case d'une grille */
  drop: [target: Omit<MoveDestination, 'owner'>]
}>()

// poupée d'équipement sur une grille de 8 × 7 cases (la main droite est à gauche de l'écran, comme dans le jeu)
const DOLL_COLS = 8
const DOLL_ROWS = 7
/** taille des cases : les panneaux passent à la ligne plutôt que de descendre sous MIN, et ne grossissent pas au-delà de MAX */
const MIN_CELL_PX = 18
const MAX_CELL_PX = 34
/**
 * largeur d'un panneau selon son nombre de colonnes : cases de même taille d'un panneau à l'autre. En glisser-déposer
 * (onglet Transfert), largeur fixe à la plus grande taille de case : les panneaux passent à la ligne sans rétrécir.
 */
const panelStyle = (cols: number) =>
  props.movable
    ? { flexShrink: 0, flexBasis: `${cols * MAX_CELL_PX}px` }
    : { flexGrow: cols, minWidth: `${cols * MIN_CELL_PX}px`, maxWidth: `${cols * MAX_CELL_PX}px` }
const SLOTS: DollSlot[] = [
  { key: 'rhand', locations: [4, 11], x: 0, y: 1, w: 2, h: 4 },
  { key: 'head', locations: [1], x: 3, y: 0, w: 2, h: 2 },
  { key: 'neck', locations: [2], x: 5, y: 1, w: 1, h: 1 },
  { key: 'torso', locations: [3], x: 3, y: 2, w: 2, h: 3 },
  { key: 'lhand', locations: [5, 12], x: 6, y: 1, w: 2, h: 4 },
  { key: 'gloves', locations: [10], x: 0, y: 5, w: 2, h: 2 },
  { key: 'rring', locations: [6], x: 2, y: 5, w: 1, h: 1 },
  { key: 'belt', locations: [8], x: 3, y: 5, w: 2, h: 1 },
  { key: 'lring', locations: [7], x: 5, y: 5, w: 1, h: 1 },
  { key: 'boots', locations: [9], x: 6, y: 5, w: 2, h: 2 },
]

// mercenaire : arme, tête, torse et main gauche (bouclier), sur une grille de 6 × 5 cases
const MERC_COLS = 6
const MERC_ROWS = 5
const MERC_SLOTS: DollSlot[] = [
  { key: 'rhand', locations: [4], x: 0, y: 0, w: 2, h: 4 },
  { key: 'head', locations: [1], x: 2, y: 0, w: 2, h: 2 },
  { key: 'torso', locations: [3], x: 2, y: 2, w: 2, h: 3 },
  { key: 'lhand', locations: [5], x: 4, y: 0, w: 2, h: 4 },
]

/** jeu d'armes affiché : 0 = principal (I), 1 = secondaire (II) */
const weaponSet = ref(0)

const inLocation = (loc: string) => props.items.filter((r) => r.location === loc)
const equipped = computed(() => inLocation('equipped'))
const merc = computed(() => inLocation('mercenary'))
/** grilles : inventaire, coffre personnel, et le cube à la demande */
const grids = computed(() => [
  { key: 'inventory', title: t('layout.inventory'), cols: 10, rows: 4, list: inLocation('inventory') },
  { key: 'stash', title: t('layout.stash'), cols: 10, rows: 10, list: inLocation('stash') },
  ...(props.showCube ? [{ key: 'cube', title: t('group.cube'), cols: 3, rows: 4, list: inLocation('cube') }] : []),
])
const hiddenIn = (loc: string) => (props.hidden ?? []).filter((c) => c.location === loc)
const highlightIn = (loc: string) => (props.highlight ?? []).filter((s) => s.location === loc)
const hasSwap = computed(() => equipped.value.some((r) => r.x === 11 || r.x === 12))

const showMerc = computed(() => !props.hideEquipment && (props.hasMercenary || merc.value.length > 0))
/** objet du mercenaire hors des quatre emplacements habituels : poupée complète */
const mercFullDoll = computed(() => merc.value.some((r) => !MERC_SLOTS.some((s) => s.locations.includes(r.x))))
const mercDoll = computed(() =>
  mercFullDoll.value
    ? { slots: SLOTS, cols: DOLL_COLS, rows: DOLL_ROWS }
    : { slots: MERC_SLOTS, cols: MERC_COLS, rows: MERC_ROWS },
)
</script>

<template>
  <div class="layout-panels">
    <section v-if="!hideEquipment" class="panel" :style="panelStyle(DOLL_COLS)">
      <div class="panel-title">
        {{ t('layout.equipment') }}
        <span v-if="hasSwap" class="swap">
          <button
            v-for="(label, i) in ['I', 'II']"
            :key="label"
            type="button"
            class="ghost small"
            :class="{ on: weaponSet === i }"
            :title="t('layout.weaponSet', { n: label })"
            @click="weaponSet = i"
          >
            {{ label }}
          </button>
        </span>
      </div>
      <EquipmentDoll
        :items="equipped"
        :slots="SLOTS"
        :cols="DOLL_COLS"
        :rows="DOLL_ROWS"
        :weapon-set="weaponSet"
        :selected-id="selectedId"
        :movable="movable"
        @select="emit('select', $event)"
        @drag="emit('drag', $event)"
        @drop="emit('drop', { place: 'equipped', slot: $event })"
      />
    </section>

    <section v-if="showMerc" class="panel" :style="panelStyle(mercDoll.cols)">
      <div class="panel-title">{{ t('group.mercenary') }} <span class="faint">({{ merc.length }})</span></div>
      <EquipmentDoll
        :items="merc"
        :slots="mercDoll.slots"
        :cols="mercDoll.cols"
        :rows="mercDoll.rows"
        :selected-id="selectedId"
        :movable="movable"
        @select="emit('select', $event)"
        @drag="emit('drag', $event)"
        @drop="emit('drop', { place: 'mercenary', slot: $event })"
      />
    </section>

    <section v-for="g in grids" :key="g.key" class="panel" :style="panelStyle(g.cols)">
      <div class="panel-title">{{ g.title }} <span class="faint">({{ g.list.length }})</span></div>
      <ItemGrid
        :items="g.list"
        :cols="g.cols"
        :rows="g.rows"
        :hidden="hiddenIn(g.key)"
        :highlight="highlightIn(g.key)"
        :selected-id="selectedId"
        :movable="movable"
        @select="emit('select', $event)"
        @drag="emit('drag', $event)"
        @drop="emit('drop', { place: g.key, cell: $event })"
      />
    </section>
  </div>
</template>

<style scoped>
/* panneaux côte à côte ; chacun grandit selon son nombre de colonnes */
.layout-panels {
  display: flex;
  flex-wrap: wrap;
  align-items: flex-start;
  gap: 12px 16px;
  margin-bottom: 10px;
}
.panel {
  flex-basis: 0;
  min-width: 0;
}
.panel-title {
  display: flex;
  align-items: center;
  gap: 6px;
  font-size: 11.5px;
  text-transform: uppercase;
  letter-spacing: 0.08em;
  color: var(--muted);
  margin-bottom: 5px;
}
.swap {
  margin-left: auto;
  display: inline-flex;
  gap: 4px;
}
.swap button {
  padding: 1px 8px;
  font-size: 11px;
  letter-spacing: 0;
}
.swap button.on {
  border-color: var(--gold-dim);
  color: var(--gold);
}
</style>
