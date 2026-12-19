<script setup lang="ts">
import { computed, onMounted, ref, watch } from 'vue'
import {
  api,
  type ApiError,
  type BufferedItem,
  type CharacterInfo,
  type DescribedItem,
  type ItemRecord,
  type MoveDestination,
  type StashInfo,
} from '../api'
import { alertDialog } from '../dialogs'
import { favourites } from '../favourites'
import { noSaveInMode } from '../gameMode'
import { t } from '../i18n'
import { isOwnSpot, itemDrag } from '../itemDrag'
import { moveBuffer, putInBuffer, takeOutOfBuffer } from '../moveBuffer'
import { unpick } from '../selection'
import { changed, store, toast } from '../store'
import BufferPanel from './BufferPanel.vue'
import FavouritesPanel from './FavouritesPanel.vue'
import ItemFavouriteLists from './ItemFavouriteLists.vue'
import ItemTooltip from './ItemTooltip.vue'
import MoveSelectionBar from './MoveSelectionBar.vue'
import OwnerPanel from './OwnerPanel.vue'

/**
 * Onglet Transfert : deux propriétaires côte à côte. Un objet glissé sur une case ou un emplacement, d'un panneau à
 * l'autre ou dans le même, est d'abord vérifié par l'aperçu ; il n'est déplacé que si l'aperçu l'accepte sans
 * avertissement, sinon la raison est affichée. Le jeu lancé ouvre une alerte, sans moyen de forcer. Le panneau du
 * tampon reçoit les objets glissés dessus ; un objet du tampon déposé sur une case y est déplacé de même, puis retiré
 * du tampon. Le panneau des favoris, sous le tampon, met une liste dans le tampon. Une colonne à droite de l'onglet
 * montre la fiche du dernier objet survolé : du tampon, d'une grille, ou le premier exemplaire d'un favori.
 */
const characters = ref<CharacterInfo[]>([])
const stashes = ref<StashInfo[]>([])
const loadError = ref<string | null>(null)
/** objet saisi : id d'API, empreinte, nom, sa place actuelle, et sa référence s'il vient du tampon */
interface Dragged {
  id: string
  contentHash: string
  name: string
  ownerId: string
  location: string
  x: number
  y: number
  reference?: string
}
/** objet saisi, jusqu'au dépôt ou à l'abandon du glisser */
const dragged = ref<Dragged | null>(null)
const place = ({ ownerId, location, x, y }: ItemRecord | BufferedItem) => ({ ownerId, location, x, y })
const fromOwner = (r: ItemRecord) =>
  (dragged.value = { id: r.id, contentHash: r.contentHash, name: r.item.name, ...place(r) })
const fromBuffer = (e: BufferedItem) =>
  (dragged.value = { id: e.itemId, contentHash: e.contentHash, name: e.name, reference: e.reference, ...place(e) })
/** la destination est la place actuelle de l'objet saisi : même propriétaire, même place, même case ou emplacement */
const isHere = (r: Dragged, dest: MoveDestination) =>
  dest.owner === r.ownerId && dest.place === r.location && isOwnSpot(dest, r)
/** dernier dépôt non déplacé : avertissements de l'aperçu, ou refus qui nomme l'objet */
const warned = ref<{ name: string; warnings: string[] } | null>(null)
const refusal = ref<string | null>(null)

/** objets lus de chaque panneau, gauche puis droite */
const ownerItems = ref<ItemRecord[][]>([[], []])
/**
 * objet survolé : l'id d'un objet d'un panneau, la référence d'un objet du tampon, ou l'identifiant du jeu d'un favori
 */
type HoverKey = { id: string } | { reference: string } | { favourite: string }
/** dernier objet survolé, dont la fiche est montrée */
const hoveredKey = ref<HoverKey | null>(null)
const hovered = computed<{ id: string; item: DescribedItem } | undefined>(() => {
  const k = hoveredKey.value
  if (!k) return undefined
  if ('id' in k) return ownerItems.value.flat().find((r) => r.id === k.id)
  if ('reference' in k) {
    const e = moveBuffer.entries.find((e) => e.reference === k.reference)
    return e && { id: e.itemId, item: e.item }
  }
  return favourites.lists.flatMap((l) => l.entries).find((e) => e.id === k.favourite)?.copies[0]
})
// l'objet survolé quitte son propriétaire (relecture, autre propriétaire) ou le tampon, ou le favori n'a plus
// d'exemplaire : sa fiche aussi, même s'il y revient
watch(hovered, (item) => {
  if (!item) hoveredKey.value = null
})
/** survol d'une tuile : sa fiche, sauf pendant un glisser */
function hover(key: HoverKey) {
  if (!itemDrag.item) hoveredKey.value = key
}

async function loadOwners() {
  try {
    ;[characters.value, stashes.value] = await Promise.all([api.characters(), api.stashes()])
    loadError.value = null
  } catch (e) {
    loadError.value = (e as Error).message
  }
}
onMounted(loadOwners)
watch(() => store.revision, loadOwners)

const ownerName = (id: string) => [...characters.value, ...stashes.value].find((o) => o.id === id)!.name

/** objet saisi, oublié au dépôt */
function take() {
  const r = dragged.value
  dragged.value = null
  return r
}
/** efface le message du dépôt précédent */
function clearResult() {
  warned.value = null
  refusal.value = null
}

async function drop(dest: MoveDestination) {
  const r = take()
  // dépôt qui ne vient pas d'un objet saisi ici (un fichier, un texte), ou sur sa propre place : rien du tout, le
  // message du dépôt précédent reste
  if (!r || isHere(r, dest)) return
  clearResult()
  try {
    const preview = await api.previewItemMove(r.id, dest)
    if (preview.warnings.length > 0) {
      warned.value = { name: r.name, warnings: preview.warnings.map((w) => w.message) }
      return
    }
    await api.moveItem(r.id, r.contentHash, dest)
    unpick(r.id)
    try {
      // retiré du tampon avant de tout relire : sinon la relecture le signalerait disparu
      if (r.reference) await takeOutOfBuffer(r.reference)
    } finally {
      // déplacé même si le retrait du tampon échoue (son refus est alors affiché)
      changed()
      toast(t('itemMove.doneOne', { name: r.name, owner: ownerName(dest.owner) }))
    }
  } catch (e) {
    if ((e as ApiError).code === 'GAME_RUNNING') void alertDialog(t('move.gameTitle'), t('itemMove.gameText'))
    else refusal.value = t('itemMove.refused', { name: r.name, message: (e as Error).message })
  }
}

/** dépôt sur le panneau du tampon : l'objet saisi dans un panneau y entre, un objet du tampon y reste */
async function putDragged() {
  const r = take()
  clearResult()
  if (!r || r.reference) return
  refusal.value = await putInBuffer(r)
}
</script>

<template>
  <div class="move-view" :class="{ dragging: dragged !== null }" @dragend="dragged = null">
    <div class="main">
      <p class="help muted">{{ t('moveView.help') }}</p>
      <p v-if="loadError" class="load-error error-text">{{ loadError }}</p>
      <!-- le mode affiché n'a aucune sauvegarde : aucun propriétaire à choisir, les panneaux restent vides -->
      <p v-if="noSaveInMode" class="no-save muted">{{ noSaveInMode }}</p>
      <MoveSelectionBar />
      <div v-if="warned || refusal" class="drop-result">
        <p v-if="refusal" class="refused error-text">{{ refusal }}</p>
        <template v-else>
          <p class="not-moved">{{ t('moveView.notMoved', { name: warned!.name }) }}</p>
          <ul class="warnings">
            <li v-for="(w, i) in warned!.warnings" :key="i">{{ w }}</li>
          </ul>
        </template>
      </div>
      <BufferPanel
        :characters="characters"
        :stashes="stashes"
        @drag="fromBuffer"
        @drop="putDragged"
        @hover="hover({ reference: $event.reference })"
      />
      <FavouritesPanel @hover="hover({ favourite: $event.id })" />
      <div class="panels">
        <OwnerPanel
          v-for="(side, i) in ['left', 'right']"
          :key="side"
          :characters="characters"
          :stashes="stashes"
          @drag="fromOwner"
          @hover="hover({ id: $event.id })"
          @items="ownerItems[i] = $event"
          @drop="drop"
        />
      </div>
    </div>
    <aside class="item-card panel">
      <ItemTooltip v-if="hovered" :item="hovered.item" />
      <ItemFavouriteLists v-if="hovered" :item-id="hovered.id" />
      <p v-else class="hover-hint muted">{{ t('moveView.hoverHint') }}</p>
    </aside>
  </div>
</template>

<style scoped>
/* l'onglet défile en entier (c'est le conteneur de défilement) : à gauche tout son contenu, à droite la colonne de
   la fiche */
.move-view {
  height: 100%;
  overflow: auto;
  padding: 14px 18px;
  display: grid;
  grid-template-columns: minmax(0, 1fr) calc(360px + var(--panel-frame));
  gap: 16px;
}
.main {
  display: flex;
  flex-direction: column;
  gap: 12px;
  min-width: 0;
}
p {
  margin: 0;
}
.warnings {
  margin: 4px 0 0;
  padding-left: 18px;
  color: #ffcc66;
}
/* la colonne de la fiche s'arrête sous son contenu et reste en vue, en haut, pendant que l'onglet défile */
.item-card {
  align-self: start;
  position: sticky;
  top: 0;
}
/* les deux propriétaires côte à côte, séparés par un trait vertical au milieu de l'écart (24 px de chaque côté) qui
   descend jusqu'au bas du plus haut des deux */
.panels {
  display: grid;
  grid-template-columns: repeat(2, minmax(0, 1fr));
  align-items: start;
}
.panels > :first-child {
  padding-right: 24px;
}
.panels > :last-child {
  align-self: stretch;
  padding-left: 24px;
  border-left: 1px solid var(--border-strong);
}
/* pendant un glisser, les tuiles laissent passer le dépôt jusqu'aux cases et emplacements dessous */
.move-view.dragging :deep(.tile) {
  pointer-events: none;
}
</style>
