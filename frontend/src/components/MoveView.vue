<script setup lang="ts">
import { computed, onMounted, ref, watch } from 'vue'
import {
  api,
  type ApiError,
  type BufferedItem,
  type CharacterInfo,
  type ItemRecord,
  type MoveDestination,
  type StashInfo,
} from '../api'
import { alertDialog } from '../dialogs'
import { t } from '../i18n'
import { itemDrag } from '../itemDrag'
import { putInBuffer, takeOutOfBuffer } from '../moveBuffer'
import { unpick } from '../selection'
import { changed, store, toast } from '../store'
import BufferPanel from './BufferPanel.vue'
import ItemTooltip from './ItemTooltip.vue'
import MoveSelectionBar from './MoveSelectionBar.vue'
import OwnerPanel from './OwnerPanel.vue'

/**
 * Onglet Transfert : deux propriétaires côte à côte. Un objet glissé sur une case ou un emplacement, d'un panneau à
 * l'autre ou dans le même, est d'abord vérifié par l'aperçu ; il n'est déplacé que si l'aperçu l'accepte sans
 * avertissement, sinon la raison est affichée. Le jeu lancé ouvre une alerte, sans moyen de forcer. Le panneau du
 * tampon reçoit les objets glissés dessus ; un objet du tampon déposé sur une case y est déplacé de même, puis retiré
 * du tampon. À droite du tampon, la fiche du dernier objet survolé d'une grille ou d'une poupée.
 */
const characters = ref<CharacterInfo[]>([])
const stashes = ref<StashInfo[]>([])
const loadError = ref<string | null>(null)
/** objet saisi : id d'API, empreinte, nom, et sa référence s'il vient du tampon */
interface Dragged {
  id: string
  contentHash: string
  name: string
  reference?: string
}
/** objet saisi, jusqu'au dépôt ou à l'abandon du glisser */
const dragged = ref<Dragged | null>(null)
const fromOwner = (r: ItemRecord) => (dragged.value = { id: r.id, contentHash: r.contentHash, name: r.item.name })
const fromBuffer = (e: BufferedItem) =>
  (dragged.value = { id: e.itemId, contentHash: e.contentHash, name: e.name, reference: e.reference })
/** dernier dépôt non déplacé : avertissements de l'aperçu, ou refus qui nomme l'objet */
const warned = ref<{ name: string; warnings: string[] } | null>(null)
const refusal = ref<string | null>(null)

/** objets lus de chaque panneau, gauche puis droite */
const ownerItems = ref<ItemRecord[][]>([[], []])
/** id du dernier objet survolé d'un panneau, dont la fiche est montrée */
const hoveredId = ref<string | null>(null)
const hovered = computed(() => ownerItems.value.flat().find((r) => r.id === hoveredId.value))
// l'objet survolé quitte son propriétaire (relecture, autre propriétaire) : sa fiche aussi, même s'il y revient
watch(hovered, (r) => {
  if (!r) hoveredId.value = null
})
/** survol d'une tuile : sa fiche, sauf pendant un glisser */
function hover(r: ItemRecord) {
  if (!itemDrag.item) hoveredId.value = r.id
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

/** objet saisi, oublié au dépôt ; le message du dépôt précédent est effacé */
function take() {
  const r = dragged.value
  dragged.value = null
  warned.value = null
  refusal.value = null
  return r
}

async function drop(dest: MoveDestination) {
  const r = take()
  // dépôt qui ne vient pas d'un objet saisi ici (un fichier, un texte)
  if (!r) return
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
  if (!r || r.reference) return
  refusal.value = await putInBuffer(r)
}
</script>

<template>
  <div class="move-view" :class="{ dragging: dragged !== null }" @dragend="dragged = null">
    <p class="help muted">{{ t('moveView.help') }}</p>
    <p v-if="loadError" class="load-error error-text">{{ loadError }}</p>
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
    <div class="buffer-row">
      <BufferPanel :characters="characters" :stashes="stashes" @drag="fromBuffer" @drop="putDragged" />
      <aside class="layout-card panel">
        <ItemTooltip v-if="hovered" :item="hovered.item" />
        <p v-else class="hover-hint muted">{{ t('moveView.hoverHint') }}</p>
      </aside>
    </div>
    <div class="panels">
      <OwnerPanel
        v-for="(side, i) in ['left', 'right']"
        :key="side"
        :characters="characters"
        :stashes="stashes"
        @drag="fromOwner"
        @hover="hover"
        @items="ownerItems[i] = $event"
        @drop="drop"
      />
    </div>
  </div>
</template>

<style scoped>
.move-view {
  height: 100%;
  overflow: auto;
  padding: 14px 18px;
  display: flex;
  flex-direction: column;
  gap: 12px;
}
p {
  margin: 0;
}
.warnings {
  margin: 4px 0 0;
  padding-left: 18px;
  color: #ffcc66;
}
/* le tampon, puis la colonne de la fiche de l'objet survolé, de la largeur de celle du tampon */
.buffer-row {
  display: flex;
  align-items: stretch;
  gap: 12px;
}
.buffer-row > .buffer-panel {
  flex: 1;
  min-width: 0;
}
.layout-card {
  flex: none;
  /* contenu aussi large que la colonne de la fiche du tampon (--card-width de BufferPanel), plus le cadre */
  width: calc(360px + var(--panel-frame));
}
/* les deux propriétaires côte à côte */
.panels {
  display: grid;
  grid-template-columns: repeat(2, minmax(0, 1fr));
  gap: 24px;
  align-items: start;
}
/* pendant un glisser, les tuiles laissent passer le dépôt jusqu'aux cases et emplacements dessous */
.move-view.dragging :deep(.tile) {
  pointer-events: none;
}
</style>
