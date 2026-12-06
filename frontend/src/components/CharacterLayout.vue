<script setup lang="ts">
import { computed, ref } from 'vue'
import type { ItemRecord, OccupiedCells } from '../api'
import { qualityClass } from '../store'
import { t } from '../i18n'
import { itemTypeIcon } from '../itemTypeIcons'

/**
 * Disposition des objets d'un personnage, comme dans le jeu : équipement (poupée), inventaire (10 × 4)
 * et coffre personnel (10 × 10). Un clic sur un objet le sélectionne.
 */
const props = defineProps<{ items: ItemRecord[]; hidden?: OccupiedCells[]; selectedId?: string | null }>()
const emit = defineEmits<{ select: [item: ItemRecord] }>()

interface Slot {
  key: string
  /** numéros d'emplacement du jeu : arme principale, puis arme secondaire */
  locations: number[]
  x: number
  y: number
  w: number
  h: number
}

// poupée d'équipement sur une grille de 8 × 7 cases (la main droite est à gauche de l'écran, comme dans le jeu)
const DOLL_COLS = 8
const DOLL_ROWS = 7
const SLOTS: Slot[] = [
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

/** jeu d'armes affiché : 0 = principal (I), 1 = secondaire (II) */
const weaponSet = ref(0)

const equipped = computed(() => props.items.filter((r) => r.location === 'equipped'))
const inventory = computed(() => props.items.filter((r) => r.location === 'inventory'))
const stash = computed(() => props.items.filter((r) => r.location === 'stash'))
const hiddenIn = (loc: string) => (props.hidden ?? []).filter((c) => c.location === loc)
const hasSwap = computed(() => equipped.value.some((r) => r.x === 11 || r.x === 12))

function slotItem(slot: Slot): ItemRecord | undefined {
  const loc = slot.locations[Math.min(weaponSet.value, slot.locations.length - 1)]
  return equipped.value.find((r) => r.x === loc)
}

/** position d'un objet dans une grille : colonnes / lignes CSS (taille réelle de l'objet en cases) */
function gridArea(x: number, y: number, w: number, h: number) {
  return { gridColumn: `${x + 1} / span ${w}`, gridRow: `${y + 1} / span ${h}` }
}
const placed = (r: ItemRecord) => gridArea(r.x, r.y, r.item.invWidth ?? 1, r.item.invHeight ?? 1)

const icon = (r: ItemRecord) => itemTypeIcon(r.item.code, r.item.category)
</script>

<template>
  <div class="layout-panels">
    <section class="panel" :style="{ flexGrow: DOLL_COLS }">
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
      <div class="grid doll" :style="{ '--cols': DOLL_COLS, '--rows': DOLL_ROWS }">
        <div
          v-for="slot in SLOTS"
          :key="slot.key"
          class="slot"
          :style="gridArea(slot.x, slot.y, slot.w, slot.h)"
          :title="slotItem(slot) ? undefined : t(`layout.slot.${slot.key}` as Parameters<typeof t>[0])"
        >
          <button
            v-if="slotItem(slot)"
            type="button"
            class="tile"
            :class="[qualityClass(slotItem(slot)!.item.quality, slotItem(slot)!.item.runeword), { sel: slotItem(slot)!.id === selectedId, eth: slotItem(slot)!.item.ethereal }]"
            :title="slotItem(slot)!.item.name"
            @click="emit('select', slotItem(slot)!)"
          >
            <img v-if="icon(slotItem(slot)!).kind === 'image'" :src="(icon(slotItem(slot)!) as { src: string }).src" alt="" />
            <svg v-else viewBox="0 0 24 24" aria-hidden="true">
              <path v-for="(d, i) in (icon(slotItem(slot)!) as { paths: string[] }).paths" :key="i" :d="d" />
            </svg>
          </button>
        </div>
      </div>
    </section>

    <section v-for="g in [
      { key: 'inventory', title: t('layout.inventory'), cols: 10, rows: 4, list: inventory },
      { key: 'stash', title: t('layout.stash'), cols: 10, rows: 10, list: stash },
    ]" :key="g.key" class="panel" :style="{ flexGrow: g.cols }">
      <div class="panel-title">{{ g.title }} <span class="faint">({{ g.list.length }})</span></div>
      <div class="grid cells" :style="{ '--cols': g.cols, '--rows': g.rows }">
        <div
          v-for="(c, i) in hiddenIn(g.key)"
          :key="`h${i}`"
          class="hidden-cell"
          :style="gridArea(c.x, c.y, c.width, c.height)"
          :title="t('layout.hidden')"
        />
        <button
          v-for="r in g.list"
          :key="r.id"
          type="button"
          class="tile"
          :class="[qualityClass(r.item.quality, r.item.runeword), { sel: r.id === selectedId, eth: r.item.ethereal }]"
          :style="placed(r)"
          :title="r.item.name"
          @click="emit('select', r)"
        >
          <img v-if="icon(r).kind === 'image'" :src="(icon(r) as { src: string }).src" alt="" />
          <svg v-else viewBox="0 0 24 24" aria-hidden="true">
            <path v-for="(d, i) in (icon(r) as { paths: string[] }).paths" :key="i" :d="d" />
          </svg>
        </button>
      </div>
    </section>
  </div>
</template>

<style scoped>
/* trois panneaux côte à côte ; chacun grandit selon son nombre de colonnes */
.layout-panels {
  display: flex;
  align-items: flex-start;
  gap: 16px;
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
/* grille de cases carrées : la hauteur suit la largeur */
.grid {
  display: grid;
  grid-template-columns: repeat(var(--cols), minmax(0, 1fr));
  grid-template-rows: repeat(var(--rows), minmax(0, 1fr));
  aspect-ratio: var(--cols) / var(--rows);
  gap: 1px;
}
.cells {
  border: 1px solid var(--border);
  border-radius: 4px;
  background-color: rgba(8, 7, 6, 0.6);
  background-image:
    linear-gradient(to right, rgba(58, 47, 35, 0.55) 1px, transparent 1px),
    linear-gradient(to bottom, rgba(58, 47, 35, 0.55) 1px, transparent 1px);
  background-size: calc(100% / var(--cols)) calc(100% / var(--rows));
}
.doll {
  gap: 3px;
}
.slot {
  display: flex;
  border: 1px solid var(--border);
  border-radius: 4px;
  background: rgba(8, 7, 6, 0.6);
}
.tile {
  display: grid;
  place-items: center;
  width: 100%;
  height: 100%;
  min-width: 0;
  min-height: 0;
  padding: 2px;
  border: 1px solid currentColor;
  border-radius: 3px;
  background: rgba(30, 25, 19, 0.85);
  cursor: pointer;
  overflow: hidden;
}
.hidden-cell {
  border: 1px dashed var(--border);
  border-radius: 3px;
  background: repeating-linear-gradient(45deg, rgba(120, 100, 70, 0.18) 0 3px, transparent 3px 6px);
}
.tile:hover {
  background: rgba(60, 48, 34, 0.9);
}
.tile.sel {
  outline: 2px solid var(--gold);
  outline-offset: -1px;
  background: rgba(80, 62, 38, 0.9);
}
.tile.eth {
  opacity: 0.7;
}
.tile img {
  max-width: 100%;
  max-height: 100%;
  object-fit: contain;
}
.tile svg {
  width: min(80%, 26px);
  height: min(80%, 26px);
  fill: none;
  stroke: currentColor;
  stroke-width: 1.5;
  stroke-linecap: round;
  stroke-linejoin: round;
}
</style>
