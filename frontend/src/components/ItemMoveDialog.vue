<script setup lang="ts">
import { computed, onMounted, ref, watch } from 'vue'
import {
  api,
  type ApiError,
  type CharacterInfo,
  type ItemRecord,
  type MoveDestination,
  type MovePreview,
  type StashInfo,
} from '../api'
import { alertDialog } from '../dialogs'
import { t, type Key } from '../i18n'
import { unpick } from '../selection'
import { changed, toast } from '../store'

/**
 * Fenêtre « Déplacer vers… » des objets choisis : propriétaire (personnage ou coffre partagé), puis place ; le backend
 * prend la première case libre. L'aperçu de chaque objet montre sa place d'arrivée ; un avertissement ou un refus rend
 * le déplacement indisponible. Les objets partent un par un, dans l'ordre de la sélection, et le premier refus arrête
 * la série.
 */
const props = defineProps<{ items: ItemRecord[] }>()
const emit = defineEmits<{ close: [] }>()

/** emplacements d'équipement du personnage (numéros du jeu) ; 11 et 12, second jeu d'armes, en extension seulement */
const EQUIPMENT_SLOTS: [number, Key][] = [
  [1, 'layout.slot.head'],
  [2, 'layout.slot.neck'],
  [3, 'layout.slot.torso'],
  [4, 'layout.slot.rhand'],
  [5, 'layout.slot.lhand'],
  [6, 'layout.slot.rring'],
  [7, 'layout.slot.lring'],
  [8, 'layout.slot.belt'],
  [9, 'layout.slot.boots'],
  [10, 'layout.slot.gloves'],
  [11, 'itemMove.slot.rhand2'],
  [12, 'itemMove.slot.lhand2'],
]
/** emplacements que le mercenaire peut porter : tête, torse, deux mains */
const MERCENARY_SLOTS = new Set([1, 3, 4, 5])

interface PlaceOption {
  value: string
  label: string
}

const characters = ref<CharacterInfo[]>([])
const stashes = ref<StashInfo[]>([])
const owner = ref('')
const place = ref('')
/** aperçus acceptés (place d'arrivée, avertissements) et refusés (message qui nomme l'objet), par id d'objet */
const previews = ref(new Map<string, MovePreview>())
const refusals = ref(new Map<string, string>())
const running = ref(false)
/** message de la série arrêtée par un refus */
const stopped = ref<string | null>(null)
/** les propriétaires n'ont pas pu être lus : aucune destination n'est proposée */
const loadError = ref<string | null>(null)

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

const ownerLabel = (o: { name: string; folder: string; archived: boolean }) =>
  o.archived ? t('itemMove.archivedOwner', { name: o.name, folder: o.folder }) : o.name

const character = computed(() => characters.value.find((c) => c.id === owner.value))
const stash = computed(() => stashes.value.find((s) => s.id === owner.value))

/** grilles du personnage, ou onglets normaux du coffre partagé */
const grids = computed<PlaceOption[]>(() => {
  if (character.value)
    return [
      { value: 'inventory', label: t('group.inventory') },
      { value: 'stash', label: t('group.stash') },
      { value: 'cube', label: t('group.cube') },
    ]
  return Array.from({ length: stash.value?.normalTabs ?? 0 }, (_, i) => ({
    value: `stash-tab-${i + 1}`,
    label: t('stash.tabN', { n: i + 1 }),
  }))
})
const equipment = computed<PlaceOption[]>(() =>
  EQUIPMENT_SLOTS.filter(([slot]) => character.value && (slot <= 10 || character.value.expansion)).map(
    ([slot, key]) => ({ value: `equipped:${slot}`, label: t(key) }),
  ),
)
const mercenary = computed<PlaceOption[]>(() =>
  character.value?.hasMercenary
    ? EQUIPMENT_SLOTS.filter(([slot]) => MERCENARY_SLOTS.has(slot)).map(([slot, key]) => ({
        value: `mercenary:${slot}`,
        label: t(key),
      }))
    : [],
)

/** destination choisie : la place `equipped:4` devient la place `equipped` et l'emplacement 4 */
function destination(): MoveDestination {
  const [key, slot] = place.value.split(':')
  const dest = { owner: owner.value, place: key }
  return slot === undefined ? dest : { ...dest, slot: Number(slot) }
}

const isGameRunning = (e: unknown) => (e as ApiError).code === 'GAME_RUNNING'
const warnGameRunning = () => alertDialog(t('move.gameTitle'), t('itemMove.gameText'))
/** refus qui nomme l'objet : « Shako: <raison du backend> » */
const refusal = (r: ItemRecord, e: unknown) =>
  t('itemMove.refused', { name: r.item.name, message: (e as Error).message })

watch(owner, () => {
  place.value = ''
})

watch(place, async () => {
  previews.value = new Map()
  refusals.value = new Map()
  stopped.value = null
  if (place.value === '') return
  const dest = destination()
  let gameRunning = false
  await Promise.all(
    props.items.map(async (r) => {
      try {
        previews.value.set(r.id, await api.previewItemMove(r.id, dest))
      } catch (e) {
        if (isGameRunning(e)) gameRunning = true
        else refusals.value.set(r.id, refusal(r, e))
      }
    }),
  )
  if (gameRunning) void warnGameRunning()
})

const canMove = computed(
  () =>
    !running.value &&
    stopped.value === null &&
    props.items.every((r) => previews.value.get(r.id)?.warnings.length === 0),
)

function arrival(p: MovePreview): string {
  const slot = p.location === 'equipped' || p.location === 'mercenary'
  if (slot) return t('itemMove.arrivalSlot', { place: p.locationLabel })
  return t('itemMove.arrival', { place: p.locationLabel, x: p.x + 1, y: p.y + 1 })
}

/**
 * L'objet choisi tel qu'il est maintenant chez son propriétaire : les ids sont des numéros d'ordre, qu'un
 * déplacement précédent a pu décaler. Il est retrouvé par son empreinte ; parmi des objets identiques, on écarte ceux
 * que la série vient de poser chez ce propriétaire (`done` : places d'arrivée).
 */
async function current(picked: ItemRecord, done: MovePreview[]): Promise<ItemRecord> {
  const items =
    picked.ownerType === 'stash'
      ? await api.stash(picked.ownerId)
      : (await api.character(picked.folder, picked.ownerName)).items
  const justMoved = (r: ItemRecord) =>
    r.ownerId === owner.value && done.some((p) => p.location === r.location && p.x === r.x && p.y === r.y)
  const found = items.find((r) => r.contentHash === picked.contentHash && !justMoved(r))
  if (!found) throw new Error(t('itemMove.notFound', { owner: picked.ownerName }))
  return found
}

async function move() {
  running.value = true
  const dest = destination()
  const done: MovePreview[] = []
  for (const picked of props.items) {
    try {
      const r = done.length === 0 ? picked : await current(picked, done)
      done.push(await api.moveItem(r.id, r.contentHash, dest))
      unpick(picked.id)
    } catch (e) {
      if (isGameRunning(e)) void warnGameRunning()
      else stopped.value = t('itemMove.stopped', { refusal: refusal(picked, e) })
      break
    }
  }
  running.value = false
  if (done.length > 0) changed()
  if (done.length === props.items.length) {
    const to = (character.value ?? stash.value)!.name
    toast(
      done.length === 1
        ? t('itemMove.doneOne', { name: props.items[0].item.name, owner: to })
        : t('itemMove.done', { n: done.length, owner: to }),
    )
    emit('close')
  }
}
</script>

<template>
  <div class="backdrop" @mousedown.self="emit('close')" @keydown.esc="emit('close')">
    <div class="dialog" role="dialog" aria-modal="true">
      <h3>{{ title }}</h3>
      <p v-if="loadError" class="load-error error-text">{{ loadError }}</p>
      <div class="destination">
        <select v-model="owner" class="owner">
          <option value="">{{ t('itemMove.chooseOwner') }}</option>
          <optgroup :label="t('itemMove.characters')">
            <option v-for="c in characters" :key="c.id" :value="c.id">{{ ownerLabel(c) }}</option>
          </optgroup>
          <optgroup :label="t('itemMove.stashes')">
            <option v-for="s in stashes" :key="s.id" :value="s.id">{{ ownerLabel(s) }}</option>
          </optgroup>
        </select>
        <select v-model="place" class="place" :disabled="owner === ''">
          <option value="">{{ t('itemMove.choosePlace') }}</option>
          <option v-for="o in grids" :key="o.value" :value="o.value">{{ o.label }}</option>
          <optgroup v-if="equipment.length > 0" :label="t('group.equipped')">
            <option v-for="o in equipment" :key="o.value" :value="o.value">{{ o.label }}</option>
          </optgroup>
          <optgroup v-if="mercenary.length > 0" :label="t('group.mercenary')">
            <option v-for="o in mercenary" :key="o.value" :value="o.value">{{ o.label }}</option>
          </optgroup>
        </select>
      </div>
      <ul class="previews">
        <li v-for="r in items" :key="r.id">
          <span v-if="refusals.has(r.id)" class="refused error-text">{{ refusals.get(r.id) }}</span>
          <template v-else>
            <span class="name">{{ r.item.name }}</span>
            <template v-if="previews.get(r.id)">
              {{ ' ' }}<span class="arrival">{{ arrival(previews.get(r.id)!) }}</span>
              <ul v-if="previews.get(r.id)!.warnings.length > 0" class="warnings">
                <li v-for="(w, i) in previews.get(r.id)!.warnings" :key="i">{{ w.message }}</li>
              </ul>
            </template>
          </template>
        </li>
      </ul>
      <p v-if="stopped" class="stopped error-text">{{ stopped }}</p>
      <div class="actions">
        <button type="button" @click="emit('close')">{{ t('cancel') }}</button>
        <button type="button" class="primary" :disabled="!canMove" @click="move">{{ t('itemMove.submit') }}</button>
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
.previews {
  list-style: none;
  margin: 0;
  padding: 0;
  display: flex;
  flex-direction: column;
  gap: 6px;
}
.arrival {
  color: var(--muted);
}
.warnings {
  margin: 4px 0 0;
  padding-left: 18px;
  color: #ffcc66;
}
.actions {
  display: flex;
  justify-content: flex-end;
  gap: 8px;
}
</style>
