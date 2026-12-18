<script setup lang="ts">
import { computed } from 'vue'
import type { GridSize, ItemRecord, MoveDestination, OccupiedCells } from '../api'
import { t } from '../i18n'
import { isMule } from '../store'
import ItemGrid from './ItemGrid.vue'
import EquipmentDoll from './EquipmentDoll.vue'
import { DOLL_COLS, DOLL_ROWS, MERC_COLS, MERC_ROWS, MERC_SLOTS, SLOTS } from '../dollSlots'
import type { Spot } from '../freeSpace'
import { unservedCells } from '../hiddenItems'

/**
 * Disposition des objets d'un personnage, comme dans le jeu : équipement (poupée), équipement du mercenaire,
 * inventaire (10 × 4), cube horadrique (3 × 4) juste sous l'inventaire, et coffre personnel (`personalStashSize` : 6 × 4
 * en Classique, 10 × 10 sinon). Les panneaux sont rangés en trois colonnes : les poupées (le mercenaire sous
 * l'équipement), l'inventaire et le cube, le coffre personnel ; ainsi dans la Vue globale de la fiche et, en
 * glisser-déposer, dans l'onglet Transfert. Un clic sur un objet le sélectionne. Les objets cachés (objets divers non listés : potions, tomes, carquois…) y sont dessinés
 * comme des objets, dans leur grille ou sur la poupée, hors du compte de leur panneau.
 * `part` n'en montre qu'une partie : les onglets Personnage et Mercenaire de la fiche y placent la poupée de leur
 * porteur.
 */
const props = defineProps<{
  /** nom du personnage : jamais de cube pour une mule, ni d'équipement en glisser-déposer */
  name: string
  items: ItemRecord[]
  hidden?: OccupiedCells[]
  /** objets cachés des grilles et de l'équipement : dessinés et déplaçables comme des objets, jamais comptés */
  hiddenItems?: ItemRecord[]
  selectedId?: string | null
  /** partie seule : poupée du personnage ou poupée du mercenaire ; sans elle, tous les panneaux */
  part?: 'equipment' | 'mercenary'
  /** affiche la poupée du mercenaire, même vide (le personnage a un mercenaire) */
  hasMercenary?: boolean
  /** emplacements libres à montrer en vert (survol d'une taille dans le bandeau de place libre) */
  highlight?: Spot[]
  /** glisser-déposer (onglet Transfert) : objets déplaçables, cases et emplacements où déposer */
  movable?: boolean
  /** propriétaire des cases et emplacements (onglet Transfert) : un objet compact d'un autre n'y tiendrait pas */
  owner?: string
  /**
   * ids des objets du personnage inutilisables (conditions non remplies), une liste par jeu d'armes : ceux du jeu
   * affiché ont le fond rouge du jeu (objets portés, charmes de l'inventaire) ; fiche du personnage seulement
   */
  unusable?: string[][]
  /** ids des objets du mercenaire inutilisables : fond rouge sur sa poupée */
  mercenaryUnusable?: string[]
  /** copie de sauvegarde (lecture seule) : ni marque du tampon ni marque des favoris sur ses tuiles */
  readOnly?: boolean
  /**
   * taille du coffre personnel (`CharacterDetail.personalStashSize` : 6 × 4 en Classique) ; sans elle (fiche pas
   * encore lue, ou poupée seule), le coffre personnel n'est pas dessiné
   */
  personalStashSize?: GridSize | null
}>()
const emit = defineEmits<{
  select: [item: ItemRecord]
  /** objet saisi */
  drag: [item: ItemRecord]
  /** objet survolé */
  hover: [item: ItemRecord]
  /** place où l'objet est déposé : emplacement d'équipement ou case d'une grille */
  drop: [target: Omit<MoveDestination, 'owner'>]
}>()

/**
 * taille des cases, la même pour toutes les parties (poupées seules ou layout entier) : les panneaux
 * rétrécissent jusqu'à MIN puis passent à la ligne plutôt que de descendre en dessous, et ne grossissent pas au-delà
 * de MAX (en glisser-déposer, toujours MAX)
 */
const MIN_CELL_PX = 18
const MAX_CELL_PX = 34
/** cadre d'un panneau (marge intérieure et bordure, `--panel-frame` de style.css), ajouté à la largeur de ses cases */
const FRAME = 'var(--panel-frame)'
const framed = (px: number) => `calc(${px}px + ${FRAME})`
/**
 * largeur d'une colonne selon le nombre de colonnes de cases de son premier panneau (les suivants en prennent leur
 * part) : cases de même taille d'un panneau à l'autre. La colonne part de la largeur du cadre et grandit selon ses
 * cases. En glisser-déposer (onglet Transfert), largeur fixe à la plus grande taille de case : les colonnes passent
 * à la ligne sans rétrécir.
 */
const columnStyle = (cols: number) =>
  props.movable
    ? { flexShrink: 0, flexBasis: framed(cols * MAX_CELL_PX) }
    : {
        flexGrow: cols,
        flexBasis: FRAME,
        minWidth: framed(cols * MIN_CELL_PX),
        maxWidth: framed(cols * MAX_CELL_PX),
      }
/** part du panneau dans sa colonne, cadre exclu : `cols` colonnes de cases sur les `first` du premier panneau */
const panelWidth = (cols: number, first: number) => ({
  width: `calc((100% - ${FRAME}) * ${cols} / ${first} + ${FRAME})`,
})
/**
 * jeu d'armes affiché : 0 = principal (I), 1 = secondaire (II) ; suivi par la fiche du personnage (`v-model`),
 * pour le porteur de l'aperçu et les statistiques
 */
const weaponSet = defineModel<number>('weaponSet', { default: 0 })
/**
 * objets inutilisables du jeu d'armes affiché ; donnés aussi aux grilles, où seuls les charmes de l'inventaire
 * peuvent y figurer
 */
const ownUnusable = computed(() => props.unusable?.[weaponSet.value])

const inLocation = (loc: string) => props.items.filter((r) => r.location === loc)
const equipped = computed(() => inLocation('equipped'))
const hiddenIn = (loc: string) => (props.hiddenItems ?? []).filter((r) => r.location === loc)
/** objets de la poupée du personnage, objets cachés équipés (carquois) compris */
const worn = computed(() => [...equipped.value, ...hiddenIn('equipped')])
const merc = computed(() => inLocation('mercenary'))
/** cases cachées de la grille, sauf celles d'un objet caché dessiné */
const hiddenCellsIn = (loc: string) =>
  unservedCells(props.hidden ?? [], hiddenIn(loc)).filter((c) => c.location === loc)
const highlightIn = (loc: string) => (props.highlight ?? []).filter((s) => s.location === loc)
const hasSwap = computed(() => worn.value.some((r) => r.x === 11 || r.x === 12))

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
 * panneaux, colonne par colonne : équipement puis mercenaire juste dessous, inventaire puis cube, coffre personnel ;
 * ceux de la partie demandée seulement. Une mule n'a ni équipement ni cube : sur sa fiche, aucune poupée ; en
 * glisser-déposer, seul son mercenaire, s'il en a un, reste où déposer
 */
const columns = computed(() => {
  const equipment: Panel = { key: 'equipped', cols: DOLL_COLS }
  const mercenary: Panel[] = showMerc.value ? [{ key: 'mercenary', cols: mercDoll.value.cols }] : []
  const muleDolls = props.movable ? mercenary : []
  const dolls = isMule(props.name) ? muleDolls : [equipment, ...mercenary]
  const cube = showCube.value ? [grid('cube', t('group.cube'), 3, 4)] : []
  const size = props.personalStashSize
  const stash = size ? [grid('stash', t('layout.stash'), size.width, size.height)] : []
  const grids = [[grid('inventory', t('layout.inventory'), 10, 4), ...cube], stash]
  const parts = { equipment: [[equipment]], mercenary: [mercenary] }
  return (props.part ? parts[props.part] : [dolls, ...grids]).filter((col) => col.length > 0)
})
</script>

<template>
  <div class="layout-panels">
    <div v-for="col in columns" :key="col[0].key" class="column" :style="columnStyle(col[0].cols)">
      <section v-for="p in col" :key="p.key" class="panel" :style="panelWidth(p.cols, col[0].cols)">
        <template v-if="p.key === 'equipped'">
          <div class="panel-title">
            {{ t('layout.equipment') }} <span class="faint">({{ equipped.length }})</span>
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
            :items="worn"
            :slots="SLOTS"
            :cols="DOLL_COLS"
            :rows="DOLL_ROWS"
            :weapon-set="weaponSet"
            :selected-id="selectedId"
            :unusable="ownUnusable"
            :movable="movable"
            :owner="owner"
            :read-only="readOnly"
            @select="emit('select', $event)"
            @drag="emit('drag', $event)"
            @hover="emit('hover', $event)"
            @drop="emit('drop', { place: 'equipped', slot: $event })"
          />
        </template>
        <template v-else-if="p.key === 'mercenary'">
          <!-- dans le bloc du mercenaire, sa poupée est son équipement -->
          <div class="panel-title">
            {{ part === 'mercenary' ? t('layout.equipment') : t('group.mercenary') }}
            <span class="faint">({{ merc.length }})</span>
          </div>
          <EquipmentDoll
            :items="merc"
            :slots="mercDoll.slots"
            :cols="mercDoll.cols"
            :rows="mercDoll.rows"
            :selected-id="selectedId"
            :unusable="mercenaryUnusable"
            :movable="movable"
            :owner="owner"
            :read-only="readOnly"
            @select="emit('select', $event)"
            @drag="emit('drag', $event)"
            @hover="emit('hover', $event)"
            @drop="emit('drop', { place: 'mercenary', slot: $event })"
          />
        </template>
        <template v-else>
          <div class="panel-title">{{ p.title }} <span class="faint">({{ p.list.length }})</span></div>
          <ItemGrid
            :items="[...p.list, ...hiddenIn(p.key)]"
            :cols="p.cols"
            :rows="p.rows"
            :hidden="hiddenCellsIn(p.key)"
            :highlight="highlightIn(p.key)"
            :selected-id="selectedId"
            :unusable="ownUnusable"
            :movable="movable"
            :owner="owner"
            :read-only="readOnly"
            @select="emit('select', $event)"
            @drag="emit('drag', $event)"
            @hover="emit('hover', $event)"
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
  min-width: 0;
}
/* titre de panneau (.panel-title de style.css) suivi du choix du jeu d'armes */
.panel-title {
  display: flex;
  align-items: center;
  gap: 6px;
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
