<script setup lang="ts">
import { computed, ref } from 'vue'
import type { ItemRecord, MoveDestination, OccupiedCells } from '../api'
import { t } from '../i18n'
import { isMule } from '../store'
import ItemGrid from './ItemGrid.vue'
import EquipmentDoll, { type DollSlot } from './EquipmentDoll.vue'
import type { Spot } from '../freeSpace'

/**
 * Disposition des objets d'un personnage, comme dans le jeu : équipement (poupée), équipement du mercenaire,
 * inventaire (10 × 4), cube horadrique (3 × 4) juste sous l'inventaire, et coffre personnel (10 × 10). Les panneaux
 * sont rangés en colonnes ; en glisser-déposer (onglet Transfert), le mercenaire passe sous l'équipement. Un clic sur
 * un objet le sélectionne.
 */
const props = defineProps<{
  /** nom du personnage : jamais de cube pour une mule */
  name: string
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
 * largeur d'une colonne selon le nombre de colonnes de cases de son premier panneau (les suivants en prennent leur
 * part) : cases de même taille d'un panneau à l'autre. En glisser-déposer (onglet Transfert), largeur fixe à la plus
 * grande taille de case : les colonnes passent à la ligne sans rétrécir.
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
const hiddenIn = (loc: string) => (props.hidden ?? []).filter((c) => c.location === loc)
const highlightIn = (loc: string) => (props.highlight ?? []).filter((s) => s.location === loc)
const hasSwap = computed(() => equipped.value.some((r) => r.x === 11 || r.x === 12))

const showMerc = computed(() => props.hasMercenary || merc.value.length > 0)
/** objet du mercenaire hors des quatre emplacements habituels : poupée complète */
const mercFullDoll = computed(() => merc.value.some((r) => !MERC_SLOTS.some((s) => s.locations.includes(r.x))))
const mercDoll = computed(() =>
  mercFullDoll.value
    ? { slots: SLOTS, cols: DOLL_COLS, rows: DOLL_ROWS }
    : { slots: MERC_SLOTS, cols: MERC_COLS, rows: MERC_ROWS },
)

/** cube horadrique (code `box`) possédé, dans l'inventaire ou le coffre personnel ; jamais pour une mule */
const showCube = computed(() => props.items.some((r) => r.item.code === 'box') && !isMule(props.name))

type GridKey = 'inventory' | 'stash' | 'cube'
type Panel =
  | { key: 'equipped'; cols: number }
  | { key: 'mercenary'; cols: number }
  | { key: GridKey; cols: number; rows: number; title: string; list: ItemRecord[] }
const grid = (key: GridKey, title: string, cols: number, rows: number): Panel => ({
  key,
  title,
  cols,
  rows,
  list: inLocation(key),
})
/**
 * panneaux, colonne par colonne : équipement, mercenaire (sous l'équipement en glisser-déposer, sinon à côté),
 * inventaire puis cube, coffre personnel
 */
const columns = computed(() => {
  const equipment: Panel = { key: 'equipped', cols: DOLL_COLS }
  const mercenary: Panel[] = showMerc.value ? [{ key: 'mercenary', cols: mercDoll.value.cols }] : []
  const dolls = props.hideEquipment ? [] : props.movable ? [[equipment, ...mercenary]] : [[equipment], mercenary]
  const cube = showCube.value ? [grid('cube', t('group.cube'), 3, 4)] : []
  return [
    ...dolls,
    [grid('inventory', t('layout.inventory'), 10, 4), ...cube],
    [grid('stash', t('layout.stash'), 10, 10)],
  ].filter((col) => col.length > 0)
})
</script>

<template>
  <div class="layout-panels">
    <div v-for="col in columns" :key="col[0].key" class="column" :style="panelStyle(col[0].cols)">
      <section v-for="p in col" :key="p.key" class="panel" :style="{ width: `${(p.cols * 100) / col[0].cols}%` }">
        <template v-if="p.key === 'equipped'">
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
        </template>
        <template v-else-if="p.key === 'mercenary'">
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
        </template>
        <template v-else>
          <div class="panel-title">{{ p.title }} <span class="faint">({{ p.list.length }})</span></div>
          <ItemGrid
            :items="p.list"
            :cols="p.cols"
            :rows="p.rows"
            :hidden="hiddenIn(p.key)"
            :highlight="highlightIn(p.key)"
            :selected-id="selectedId"
            :movable="movable"
            @select="emit('select', $event)"
            @drag="emit('drag', $event)"
            @drop="emit('drop', { place: p.key, cell: $event })"
          />
        </template>
      </section>
    </div>
  </div>
</template>

<style scoped>
/* colonnes côte à côte ; chacune grandit selon le nombre de colonnes de cases de son premier panneau */
.layout-panels {
  display: flex;
  flex-wrap: wrap;
  align-items: flex-start;
  gap: 12px 16px;
  margin-bottom: 10px;
}
/* colonne de panneaux : le premier en donne la largeur, les suivants en prennent leur part */
.column {
  display: flex;
  flex-direction: column;
  gap: 12px;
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
