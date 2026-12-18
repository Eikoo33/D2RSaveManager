<script setup lang="ts">
import { computed, onMounted, ref, watch } from 'vue'
import {
  api,
  type ApiError,
  type CharacterInfo,
  type GridSize,
  type ItemRecord,
  type MoveDestination,
  type MovePreview,
  type MoveSeriesItem,
  type OccupiedCells,
  type StashInfo,
} from '../api'
import { alertDialog } from '../dialogs'
import { DOLL_COLS, DOLL_ROWS, MERC_COLS, MERC_ROWS, MERC_SLOTS, SLOTS } from '../dollSlots'
import { t } from '../i18n'
import { ownerLabel, recordOwner } from '../ownerLabel'
import { isOwnSpot } from '../itemDrag'
import { unservedCells } from '../hiddenItems'
import { unpick } from '../selection'
import { changed, isMule, toast } from '../store'
import EquipmentDoll from './EquipmentDoll.vue'
import ItemGrid from './ItemGrid.vue'
import ItemTile from './ItemTile.vue'

/**
 * Fenêtre « Déplacer vers… » des objets choisis : propriétaire (personnage ou coffre partagé), puis place (une grille,
 * l'équipement, celui du mercenaire ou un onglet). L'aperçu de la série (un seul appel) place chaque objet après les
 * précédents, à la première case libre ou au premier emplacement libre qui l'accepte (choisi par le serveur) ; la place
 * choisie est dessinée (grille ou poupée) avec ses objets et les objets arrivants, entourés de la couleur du tampon,
 * qu'on peut glisser vers une autre case ou un autre emplacement. Les objets de la série sont montrés en tuiles, tous
 * inclus d'abord ; un clic exclut ou réinclut une tuile, et l'aperçu est redemandé pour les seuls objets inclus (un
 * objet exclu n'est pas déplacé et reste coché). Seuls les avertissements et les refus sont écrits, sous la tuile,
 * grisée, de leur objet, qui n'est pas déplacé. Dès qu'un objet inclus est déplaçable, le déplacement est disponible :
 * un avertissement nomme alors ceux qui partiront et renvoie aux tuiles grisées pour les autres. Les objets
 * déplaçables partent un par un, dans l'ordre de pose, chacun à la place de son aperçu, et le premier refus arrête la
 * série. Un objet déjà à la place se glisse aussi vers une autre case ou un autre emplacement : c'est une
 * réorganisation, demandée et exécutée avant la série, dans l'ordre des dépôts.
 */
const props = defineProps<{ items: ItemRecord[] }>()
const emit = defineEmits<{ close: [] }>()

/**
 * taille des grilles du personnage, sauf son coffre personnel (`personalStashSize` de sa fiche) ; un onglet de coffre
 * partagé fait 10 × 10
 */
const GRID_SIZES: Record<string, [number, number]> = { inventory: [10, 4], cube: [3, 4] }
/** taille d'une case de l'aperçu, en px (celle des grilles de l'onglet Transfert) */
const CELL_PX = 34

interface PlaceOption {
  value: string
  label: string
}

const characters = ref<CharacterInfo[]>([])
const stashes = ref<StashInfo[]>([])
const owner = ref('')
const place = ref('')
/** aperçus acceptés (place d'arrivée, avertissements) et refusés (raison, écrite sous la tuile), par id d'objet */
const previews = ref(new Map<string, MovePreview>())
const refusals = ref(new Map<string, string>())
const running = ref(false)
/** message de la série arrêtée par un refus */
const stopped = ref<string | null>(null)
/** les propriétaires n'ont pas pu être lus : aucune destination n'est proposée */
const loadError = ref<string | null>(null)
/** objets (objets cachés compris) et cases cachées du propriétaire choisi, ou l'erreur de leur lecture */
const ownerItems = ref<ItemRecord[]>([])
const ownerHidden = ref<OccupiedCells[]>([])
/** coffre personnel du personnage choisi, lu avec sa fiche (6 × 4 en Classique) ; null avant la lecture */
const ownerStashSize = ref<GridSize | null>(null)
const layoutError = ref<string | null>(null)
/** case ou emplacement choisi en glissant, par id d'objet ; oublié quand la destination change */
const chosen = ref(new Map<string, Omit<MoveSeriesItem, 'itemId'>>())
/**
 * réorganisations : objets déjà à la place glissés ailleurs, avec leur case ou emplacement choisi, dans l'ordre des
 * dépôts (un objet redéposé passe en dernier) ; oubliées quand la place change
 */
const rearranged = ref(new Map<string, { item: ItemRecord; at: Omit<MoveSeriesItem, 'itemId'> }>())
/** places d'arrivée des réorganisations acceptées sans avertissement, par id d'objet */
const moved = ref(new Map<string, MovePreview>())
/** réorganisations annulées par le serveur (refus ou avertissement), écrites au-dessus de l'aperçu */
const rearrangeErrors = ref<string[]>([])
/** objet saisi dans l'aperçu, à sa place dessinée */
const dragged = ref<ItemRecord | null>(null)
/** ids des objets exclus de la série : ni dans l'aperçu, ni déplacés */
const excluded = ref(new Set<string>())
/** objets inclus, dans l'ordre de la sélection */
const included = computed(() => props.items.filter((r) => !excluded.value.has(r.id)))

onMounted(async () => {
  try {
    ;[characters.value, stashes.value] = await Promise.all([api.characters(), api.stashes()])
  } catch (e) {
    loadError.value = (e as Error).message
  }
})

const title = computed(() =>
  props.items.length === 1
    ? t('itemMove.titleOne', { name: props.items[0].item.name })
    : t('itemMove.title', { n: props.items.length }),
)

/** personnages de la liste des propriétaires, les actifs puis les mules, chacun dans l'ordre reçu */
const activeCharacters = computed(() => characters.value.filter((c) => !isMule(c.name)))
const mules = computed(() => characters.value.filter((c) => isMule(c.name)))
const character = computed(() => characters.value.find((c) => c.id === owner.value))
const stash = computed(() => stashes.value.find((s) => s.id === owner.value))

/**
 * places du personnage : ses grilles (le cube s'il en a un, sauf pour une mule), son équipement (sauf pour une mule)
 * et celui de son mercenaire s'il en a un, sans emplacement (le serveur pose chaque objet au premier emplacement libre
 * qui l'accepte) ;
 * ou onglets normaux du coffre partagé
 */
const places = computed<PlaceOption[]>(() => {
  const c = character.value
  if (c) {
    const mule = isMule(c.name)
    return [
      { value: 'inventory', label: t('group.inventory') },
      { value: 'stash', label: t('group.stash') },
      ...(c.hasCube && !mule ? [{ value: 'cube', label: t('group.cube') }] : []),
      ...(mule ? [] : [{ value: 'equipped', label: t('group.equipped') }]),
      ...(c.hasMercenary ? [{ value: 'mercenary', label: t('group.mercenary') }] : []),
    ]
  }
  return Array.from({ length: stash.value?.normalTabs ?? 0 }, (_, i) => ({
    value: `stash-tab-${i + 1}`,
    label: t('stash.tabN', { n: i + 1 }),
  }))
})
/** destination choisie, sans case ni emplacement : ceux de chaque objet viennent de son aperçu ou du glisser */
const destination = (): MoveDestination => ({ owner: owner.value, place: place.value })

const isGameRunning = (e: unknown) => (e as ApiError).code === 'GAME_RUNNING'
const warnGameRunning = () => alertDialog(t('move.gameTitle'), t('itemMove.gameText'))
/** refus qui nomme l'objet : « Shako: <raison du backend> » */
const refusal = (r: ItemRecord, e: unknown) =>
  t('itemMove.refused', { name: r.item.name, message: (e as Error).message })

watch(owner, () => {
  place.value = ''
})

/** lit les objets du propriétaire choisi, pour dessiner la place */
async function readOwner() {
  try {
    const res = character.value
      ? await api.character(character.value.folder, character.value.name)
      : { ...(await api.stash(owner.value)), personalStashSize: null }
    ownerStashSize.value = res.personalStashSize
    ownerItems.value = [...res.items, ...res.hiddenItems]
    ownerHidden.value = unservedCells(res.hiddenCells, res.hiddenItems)
  } catch (e) {
    layoutError.value = (e as Error).message
  }
}

/**
 * clé de pose d'un objet : sa place est choisie, sinon sa hauteur et sa surface (les plus grands d'abord), sinon il est
 * sans taille
 */
function placingKey(r: ItemRecord): number[] {
  const { invWidth: w, invHeight: h } = r.item
  if (chosen.value.has(r.id)) return [0, 0, 0]
  return w && h ? [1, -h, -w * h] : [2, 0, 0]
}

/**
 * ordre de pose de la série, celui de l'aperçu et du déplacement (le serveur pose chaque objet sans place choisie sur
 * la première case libre) : les places choisies, puis les plus grands, puis les objets sans taille ; à égalité, l'ordre
 * de la série (tri stable)
 */
function inPlacingOrder(items: ItemRecord[]): ItemRecord[] {
  return [...items].sort((a, b) => {
    const [ka, kb] = [placingKey(a), placingKey(b)]
    return ka[0] - kb[0] || ka[1] - kb[1] || ka[2] - kb[2]
  })
}

/**
 * aperçu des réorganisations, dans l'ordre des dépôts, puis de la série des objets inclus, dans l'ordre de pose, avec
 * les places choisies en glissant ; une erreur de la requête refuse chaque objet de la série. Une réorganisation
 * refusée ou avertie est annulée, son message écrit, et l'aperçu redemandé sans elle. Sans objet à demander, rien
 * n'est demandé (le serveur refuse une série vide) : rien n'arrive.
 */
async function previewSeries(): Promise<void> {
  const settled = [...rearranged.value.values()]
  const series = inPlacingOrder(included.value)
  const accepted = new Map<string, MovePreview>()
  const refused = new Map<string, string>()
  const placed = new Map<string, MovePreview>()
  if (settled.length + series.length > 0) {
    try {
      const res = await api.previewItemMoveSeries(destination(), [
        ...settled.map(({ item, at }) => ({ itemId: item.id, ...at })),
        ...series.map((r) => ({ itemId: r.id, ...chosen.value.get(r.id) })),
      ])
      let cancelled = false
      settled.forEach(({ item }, i) => {
        const { preview, error } = res.items[i]
        if (preview?.warnings.length === 0) placed.set(item.id, preview)
        else {
          const message = error?.message ?? preview!.warnings.map((w) => w.message).join(', ')
          rearrangeErrors.value.push(t('itemMove.refused', { name: item.item.name, message }))
          rearranged.value.delete(item.id)
          cancelled = true
        }
      })
      if (cancelled) return previewSeries()
      res.items.slice(settled.length).forEach((e, i) => {
        if (e.preview) accepted.set(series[i].id, e.preview)
        else refused.set(series[i].id, e.error!.message)
      })
    } catch (e) {
      if (isGameRunning(e)) void warnGameRunning()
      else for (const r of series) refused.set(r.id, (e as Error).message)
    }
  }
  previews.value = accepted
  refusals.value = refused
  moved.value = placed
}

watch(place, async () => {
  previews.value = new Map()
  refusals.value = new Map()
  stopped.value = null
  chosen.value = new Map()
  rearranged.value = new Map()
  moved.value = new Map()
  rearrangeErrors.value = []
  ownerItems.value = []
  ownerHidden.value = []
  ownerStashSize.value = null
  layoutError.value = null
  if (place.value === '') return
  await Promise.all([readOwner(), previewSeries()])
})

/**
 * inclut ou exclut l'objet (qui perd alors sa place choisie), puis redemande l'aperçu de la série ; un objet réinclus
 * n'est plus une réorganisation : il arrive avec la série
 */
async function toggle(r: ItemRecord) {
  if (excluded.value.delete(r.id)) rearranged.value.delete(r.id)
  else {
    excluded.value.add(r.id)
    chosen.value.delete(r.id)
  }
  if (place.value !== '') await previewSeries()
}

/** objets déplaçables : aperçu accepté sans avertissement, dans l'ordre de la série */
const movable = computed(() => props.items.filter((r) => previews.value.get(r.id)?.warnings.length === 0))
const canMove = computed(() => !running.value && stopped.value === null && movable.value.length > 0)
/** infobulle de « Move » : ce qu'il fait, ou pourquoi il est grisé */
const moveHint = computed(() =>
  running.value
    ? t('itemMove.submitRunning')
    : stopped.value !== null
      ? t('itemMove.submitStopped')
      : movable.value.length === 0
        ? t('itemMove.submitNoRoom')
        : t('itemMove.submitHint'),
)
/** une partie seulement de la série sera déplacée : l'avertissement nomme les objets qui partiront */
const partial = computed(() => movable.value.length > 0 && movable.value.length < included.value.length)
const partialMoved = computed(() =>
  t('itemMove.partialMoved', {
    n: movable.value.length,
    total: included.value.length,
    names: movable.value.map((r) => r.item.name).join(', '),
  }),
)

const isDoll = computed(() => place.value === 'equipped' || place.value === 'mercenary')
const doll = computed(() =>
  place.value === 'mercenary'
    ? { slots: MERC_SLOTS, cols: MERC_COLS, rows: MERC_ROWS }
    : { slots: SLOTS, cols: DOLL_COLS, rows: DOLL_ROWS },
)
/** taille de la grille choisie ; null pour le coffre personnel tant que la fiche n'est pas lue (rien n'est dessiné) */
const gridSize = computed<[number, number] | null>(() => {
  const stash = ownerStashSize.value
  if (place.value === 'stash') return stash && [stash.width, stash.height]
  return GRID_SIZES[place.value] ?? [10, 10]
})
const layoutCols = computed(() => (isDoll.value ? doll.value.cols : gridSize.value![0]))
/** objets arrivants, chacun à la place de son aperçu */
const arriving = computed(() =>
  props.items.flatMap((r) => {
    const p = previews.value.get(r.id)
    return p ? [{ ...r, location: p.location, x: p.x, y: p.y }] : []
  }),
)
/** objets déjà à cette place (les objets inclus n'y sont dessinés qu'à leur arrivée), à leur place d'origine */
const settledItems = computed(() =>
  ownerItems.value.filter((r) => r.location === place.value && !included.value.some((p) => p.id === r.id)),
)
/** objets déjà à cette place, les réorganisés à leur nouvelle place, puis les arrivants */
const layoutItems = computed(() => [
  ...settledItems.value.map((r) => {
    const p = moved.value.get(r.id)
    return p ? { ...r, x: p.x, y: p.y } : r
  }),
  ...arriving.value,
])
/** un objet qui arrive dans une main du second jeu d'armes (11, 12) montre le jeu II */
const weaponSet = computed(() => (arriving.value.some((r) => r.x > 10) ? 1 : 0))
const arrivingIds = computed(() => arriving.value.map((r) => r.id))
const hiddenHere = computed(() => ownerHidden.value.filter((c) => c.location === place.value))

/** objet saisi dans l'aperçu : un arrivant, ou un objet déjà à la place */
function drag(r: ItemRecord) {
  dragged.value = r
}
/**
 * dépôt de l'objet saisi, rien sur sa place dessinée : un arrivant y prend sa place choisie ; un objet déjà à la place
 * y devient une réorganisation, la dernière, annulée s'il est redéposé à sa place d'origine. L'aperçu est redemandé.
 */
async function drop(choice: Omit<MoveSeriesItem, 'itemId'>) {
  const r = dragged.value
  dragged.value = null
  if (r === null || isOwnSpot(choice, r)) return
  if (arrivingIds.value.includes(r.id)) chosen.value.set(r.id, choice)
  else {
    const origin = settledItems.value.find((o) => o.id === r.id)!
    rearranged.value.delete(r.id)
    if (!isOwnSpot(choice, origin)) rearranged.value.set(r.id, { item: origin, at: choice })
  }
  rearrangeErrors.value = []
  await previewSeries()
}

/** destination d'un objet : la case (grille) ou l'emplacement (poupée) de son aperçu */
function arrivalOf(p: MovePreview): MoveDestination {
  const { owner, place } = destination()
  return isDoll.value ? { owner, place, slot: p.x } : { owner, place, cell: { x: p.x, y: p.y } }
}

/** objets actuels du propriétaire de l'objet choisi, objets cachés compris */
async function itemsOfOwner(picked: ItemRecord): Promise<ItemRecord[]> {
  const res =
    picked.ownerType === 'stash'
      ? await api.stash(picked.ownerId)
      : await api.character(picked.folder, picked.ownerName)
  return [...res.items, ...res.hiddenItems]
}

/**
 * L'objet choisi tel qu'il est maintenant chez son propriétaire : les ids sont des numéros d'ordre, qu'un
 * déplacement précédent a pu décaler. Il est retrouvé par son empreinte ; parmi des objets identiques, on écarte ceux
 * que la série vient de poser chez ce propriétaire (`done` : places d'arrivée).
 */
async function current(picked: ItemRecord, done: MovePreview[]): Promise<ItemRecord> {
  const items = await itemsOfOwner(picked)
  const justMoved = (r: ItemRecord) =>
    r.ownerId === owner.value && done.some((p) => p.location === r.location && p.x === r.x && p.y === r.y)
  const found = items.find((r) => r.contentHash === picked.contentHash && !justMoved(r))
  if (!found) throw new Error(t('itemMove.notFound', { owner: picked.ownerName }))
  return found
}

/**
 * exécute les réorganisations, dans l'ordre des dépôts, puis les objets déplaçables de la série, dans l'ordre de pose,
 * chacun à la place de son aperçu ; le premier refus arrête tout. Seuls les objets arrivants quittent la sélection et
 * sont comptés par le toast.
 */
async function move() {
  running.value = true
  const done: MovePreview[] = []
  const series = inPlacingOrder(movable.value)
  const steps = [
    ...[...moved.value].map(([id, at]) => ({ picked: rearranged.value.get(id)!.item, at, arrives: false })),
    ...series.map((picked) => ({ picked, at: previews.value.get(picked.id)!, arrives: true })),
  ]
  for (const { picked, at, arrives } of steps) {
    try {
      const r = done.length === 0 ? picked : await current(picked, done)
      done.push(await api.moveItem(r.id, r.contentHash, arrivalOf(at)))
      if (arrives) unpick(picked.id)
    } catch (e) {
      if (isGameRunning(e)) void warnGameRunning()
      else stopped.value = t('itemMove.stopped', { refusal: refusal(picked, e) })
      break
    }
  }
  running.value = false
  if (done.length > 0) changed()
  if (done.length === steps.length) {
    const to = (character.value ?? stash.value)!.name
    const total = included.value.length
    const n = series.length
    toast(
      n < total
        ? t('itemMove.donePartial', { n, total, owner: to })
        : n === 1
          ? t('itemMove.doneOne', { name: series[0].item.name, owner: to })
          : t('itemMove.done', { n, owner: to }),
    )
    emit('close')
  }
}
</script>

<template>
  <div class="backdrop" @mousedown.self="emit('close')" @keydown.esc="emit('close')">
    <div class="dialog" role="dialog" aria-modal="true">
      <h3>{{ title }}</h3>
      <ul class="series">
        <li
          v-for="r in items"
          :key="r.id"
          class="member"
          :class="{ excluded: excluded.has(r.id), blocked: refusals.has(r.id) || previews.get(r.id)?.warnings.length }"
        >
          <label>
            <input type="checkbox" :checked="!excluded.has(r.id)" @change="toggle(r)" />
            <ItemTile :item="r.item" :owner="recordOwner(r)" :place="r.locationLabel" />
          </label>
          <p v-if="refusals.has(r.id)" class="reason refused error-text">{{ refusals.get(r.id) }}</p>
          <ul v-else-if="previews.get(r.id)?.warnings.length" class="reason warnings">
            <li v-for="(w, i) in previews.get(r.id)!.warnings" :key="i">{{ w.message }}</li>
          </ul>
        </li>
      </ul>
      <p v-if="loadError" class="load-error error-text">{{ loadError }}</p>
      <div class="destination">
        <select v-model="owner" class="owner">
          <option value="">{{ t('itemMove.chooseOwner') }}</option>
          <optgroup v-if="activeCharacters.length" :label="t('activeCharacters')">
            <option v-for="c in activeCharacters" :key="c.id" :value="c.id">{{ ownerLabel(c) }}</option>
          </optgroup>
          <optgroup v-if="mules.length" :label="t('chars.mules')">
            <option v-for="c in mules" :key="c.id" :value="c.id">{{ ownerLabel(c) }}</option>
          </optgroup>
          <optgroup v-if="stashes.length" :label="t('itemMove.stashes')">
            <option v-for="s in stashes" :key="s.id" :value="s.id">{{ ownerLabel(s) }}</option>
          </optgroup>
        </select>
        <select v-model="place" class="place" :disabled="owner === ''">
          <option value="">{{ t('itemMove.choosePlace') }}</option>
          <option v-for="o in places" :key="o.value" :value="o.value">{{ o.label }}</option>
        </select>
      </div>
      <p v-for="(m, i) in rearrangeErrors" :key="i" class="rearrange-error error-text">{{ m }}</p>
      <p v-if="layoutError" class="layout-error error-text">{{ layoutError }}</p>
      <div
        v-else-if="place !== '' && (isDoll || gridSize)"
        class="preview-layout"
        :class="{ dragging: dragged !== null }"
        :style="{ width: `${layoutCols * CELL_PX}px` }"
        @dragend="dragged = null"
      >
        <EquipmentDoll
          v-if="isDoll"
          :items="layoutItems"
          :slots="doll.slots"
          :cols="doll.cols"
          :rows="doll.rows"
          :weapon-set="weaponSet"
          :arriving="arrivingIds"
          movable
          @drag="drag"
          @drop="drop({ slot: $event })"
        />
        <ItemGrid
          v-else
          :items="layoutItems"
          :cols="gridSize![0]"
          :rows="gridSize![1]"
          :hidden="hiddenHere"
          :arriving="arrivingIds"
          movable
          @drag="drag"
          @drop="drop({ cell: $event })"
        />
      </div>
      <p v-if="rearranged.size > 0" class="rearrange-note muted">{{ t('itemMove.rearrangeNote') }}</p>
      <div v-if="partial" class="partial">
        <p>{{ partialMoved }}</p>
        <p>{{ t('itemMove.partialNotMoved') }}</p>
      </div>
      <p v-if="stopped" class="stopped error-text">{{ stopped }}</p>
      <div class="actions">
        <button type="button" :title="t('itemMove.cancelHint')" @click="emit('close')">{{ t('cancel') }}</button>
        <button type="button" class="primary" :disabled="!canMove" :title="moveHint" @click="move">
          {{ t('itemMove.submit') }}
        </button>
      </div>
    </div>
  </div>
</template>

<style scoped>
.backdrop {
  position: fixed;
  inset: 0;
  background: rgba(0, 0, 0, 0.6);
  display: grid;
  place-items: center;
  /* sous les boîtes de DialogHost (100) : l'alerte du jeu en cours s'affiche par-dessus */
  z-index: 90;
}
.dialog {
  width: min(560px, calc(100vw - 32px));
  max-height: calc(100vh - 32px);
  overflow: auto;
  background: var(--panel-2);
  border: 1px solid var(--border-strong);
  border-radius: 10px;
  padding: 20px;
  display: flex;
  flex-direction: column;
  gap: 14px;
  box-shadow: var(--shadow);
}
h3,
p {
  margin: 0;
}
.destination {
  display: flex;
  flex-wrap: wrap;
  gap: 8px;
}
.destination select {
  flex: 1 1 200px;
}
/* tuiles des objets de la série, comme celles du tampon : colonnes de 220 px au moins qui remplissent la largeur */
.series {
  list-style: none;
  margin: 0;
  padding: 0;
  display: grid;
  grid-template-columns: repeat(auto-fill, minmax(220px, 1fr));
  gap: 6px;
  align-items: start;
}
.member {
  display: flex;
  flex-direction: column;
  gap: 3px;
}
/* la tuile entière inclut ou exclut l'objet (sa case) ; incluse : bordure or atténué */
.member label {
  display: flex;
  align-items: center;
  gap: 8px;
  min-height: 64px;
  box-sizing: border-box;
  padding: 4px 6px;
  border: 1px solid var(--gold-dim);
  border-radius: 6px;
  cursor: pointer;
}
.member label:hover {
  background: var(--panel-3);
}
.member input {
  flex: none;
  margin: 0;
  accent-color: var(--gold);
}
/* exclue : bordure pointillée neutre, tuile atténuée */
.member.excluded label {
  border: 1px dashed var(--border);
  opacity: 0.45;
}
/* refusée ou avertie : image et texte grisés ; la raison, dessous, garde sa couleur */
.member.blocked .item-tile {
  filter: grayscale(1);
  opacity: 0.6;
}
.reason {
  margin: 0;
  padding: 0 6px;
  font-size: 12px;
}
.preview-layout {
  max-width: 100%;
  align-self: center;
}
/* pendant le glisser, les tuiles laissent passer le pointeur : le dépôt atteint les cases et les emplacements */
.preview-layout.dragging :deep(.tile) {
  pointer-events: none;
}
/* avertissement du déplacement partiel : jaune des avertissements, filet à gauche ; les raisons sont sous les tuiles */
.partial {
  display: flex;
  flex-direction: column;
  gap: 4px;
  padding-left: 10px;
  border-left: 3px solid #ffcc66;
  color: #ffcc66;
}
.warnings {
  padding-left: 24px;
  color: #ffcc66;
}
.actions {
  display: flex;
  justify-content: flex-end;
  gap: 8px;
}
</style>
