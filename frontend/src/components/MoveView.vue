<script setup lang="ts">
import { onMounted, ref, watch } from 'vue'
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
import { putInBuffer, takeOutOfBuffer } from '../moveBuffer'
import { unpick } from '../selection'
import { changed, store, toast } from '../store'
import BufferPanel from './BufferPanel.vue'
import MoveSelectionBar from './MoveSelectionBar.vue'
import OwnerPanel from './OwnerPanel.vue'

/**
 * Onglet Transfert : deux propriétaires côte à côte. Un objet glissé sur une case ou un emplacement, d'un panneau à
 * l'autre ou dans le même, est d'abord vérifié par l'aperçu ; il n'est déplacé que si l'aperçu l'accepte sans
 * avertissement, sinon la raison est affichée. Le jeu lancé ouvre une alerte, sans moyen de forcer. Le panneau du
 * tampon reçoit les objets glissés dessus ; un objet du tampon déposé sur une case y est déplacé de même, puis retiré
 * du tampon.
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
  refusal.value = (await putInBuffer([r])).refused[0] ?? null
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
    <BufferPanel :characters="characters" :stashes="stashes" @drag="fromBuffer" @drop="putDragged" />
    <div class="panels">
      <OwnerPanel
        v-for="side in ['left', 'right']"
        :key="side"
        :characters="characters"
        :stashes="stashes"
        @drag="fromOwner"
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
