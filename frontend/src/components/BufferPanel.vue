<script setup lang="ts">
import { ref } from 'vue'
import type { BufferedItem, BufferReference, CharacterInfo, StashInfo } from '../api'
import { confirmDialog } from '../dialogs'
import { t } from '../i18n'
import { ownerLabel } from '../ownerLabel'
import { endItemDrag, enterDropZone, itemDrag, leaveDropZone, startItemDrag } from '../itemDrag'
import { closeNotice, emptyBuffer, followBuffer, moveBuffer, takeOutOfBuffer } from '../moveBuffer'
import ItemTile from './ItemTile.vue'

/**
 * Panneau du tampon de l'onglet Transfert : les objets mis de côté (ils restent dans leur sauvegarde), en tuiles
 * (image, nom, propriétaire, et place dessous) ; le survol d'une tuile est signalé, pour montrer sa fiche. Un objet
 * glissé sur le panneau y entre ; un objet du tampon se glisse sur une case ou un emplacement pour l'y déplacer. Les
 * messages des références retirées ou non vérifiées restent jusqu'à leur fermeture. Le tampon est relu à chaque
 * changement des sauvegardes.
 */
const props = defineProps<{ characters: CharacterInfo[]; stashes: StashInfo[] }>()
const emit = defineEmits<{
  /** objet du tampon saisi */
  drag: [entry: BufferedItem]
  /** dépôt sur le panneau */
  drop: []
  /** tuile survolée */
  hover: [entry: BufferedItem]
}>()

/** échec de la dernière action du panneau (retirer, vider) */
const refusal = ref<string | null>(null)

followBuffer()

/** nom du propriétaire, comme dans les listes de propriétaires ; son id tant qu'il n'est pas lu */
function entryOwner(entry: BufferedItem) {
  const o = [...props.characters, ...props.stashes].find((o) => o.id === entry.ownerId)
  return o ? ownerLabel(o) : entry.ownerId
}

async function remove(reference: BufferReference, name: string) {
  refusal.value = null
  try {
    await takeOutOfBuffer(reference)
  } catch (e) {
    refusal.value = t('itemMove.refused', { name, message: (e as Error).message })
  }
}

async function clear() {
  refusal.value = null
  if (!(await confirmDialog(t('buffer.clearTitle'), t('buffer.clearText'), t('buffer.clearOk')))) return
  try {
    await emptyBuffer()
  } catch (e) {
    refusal.value = (e as Error).message
  }
}

/**
 * Le panneau, comme zone de dépôt : entouré de blanc tant qu'un objet glissé le survole (le compteur d'entrées de
 * `itemDrag` ignore le passage d'une tuile à l'autre), sauf une entrée du tampon, qui y est déjà. Un objet compact
 * (rune, gemme, potion…) ne va jamais dans le tampon : le dépôt ne lui est pas proposé, ni le contour.
 */
const zone = Symbol('tampon')
/** une entrée du tampon est en cours de glisser */
const ownDrag = ref(false)
/** l'objet glissé est un objet compact */
const compactDrag = () => !!itemDrag.item?.stayIn
function enter() {
  if (!ownDrag.value && !compactDrag()) enterDropZone(zone)
}
/** survol : le dépôt est accepté, sauf pour un objet compact */
function over(e: DragEvent) {
  if (!compactDrag()) e.preventDefault()
}
function dropHere() {
  endItemDrag()
  emit('drop')
}

function dragStart(e: DragEvent, entry: BufferedItem) {
  startItemDrag(e, entry.itemId, entry.invWidth, entry.invHeight, entry.equipSlots)
  ownDrag.value = true
  emit('drag', entry)
}
function dragEnd() {
  ownDrag.value = false
  endItemDrag()
}
</script>

<template>
  <section
    class="buffer-panel panel"
    :class="{ 'drop-target': itemDrag.zone === zone }"
    @dragenter="enter"
    @dragleave="leaveDropZone(zone)"
    @dragover="over"
    @drop.prevent="dropHere"
  >
    <div class="head">
      <div class="panel-title">{{ t('buffer.title', { n: moveBuffer.entries.length }) }}</div>
      <button
        v-if="moveBuffer.entries.length > 0 || moveBuffer.unverified.length > 0"
        type="button"
        class="small clear"
        :title="t('buffer.clearHint')"
        @click="clear"
      >
        {{ t('buffer.clear') }}
      </button>
    </div>
    <p v-if="moveBuffer.loadError" class="load-error error-text">{{ moveBuffer.loadError }}</p>
    <p v-if="refusal" class="refused error-text">{{ refusal }}</p>
    <ul v-if="moveBuffer.notices.length > 0" class="notices">
      <li v-for="n in moveBuffer.notices" :key="n.key" class="notice" :class="n.kind">
        <span class="text">{{
          n.kind === 'removed'
            ? t('buffer.removed', { name: n.name, message: n.message! })
            : t('buffer.unverified', { name: n.name, file: n.file! })
        }}</span>
        <button
          v-if="n.kind === 'unverified'"
          type="button"
          class="small remove-reference"
          :title="t('buffer.removeUnverifiedHint')"
          @click="remove(n.reference!, n.name)"
        >
          {{ t('buffer.remove') }}
        </button>
        <button type="button" class="ghost close" :title="t('close')" @click="closeNotice(n.key)">✕</button>
      </li>
    </ul>
    <ul v-if="moveBuffer.entries.length > 0" class="entries">
      <li
        v-for="e in moveBuffer.entries"
        :key="e.reference"
        class="entry"
        draggable="true"
        @mouseenter="emit('hover', e)"
        @dragstart="dragStart($event, e)"
        @dragend="dragEnd"
      >
        <ItemTile :item="e.item" :owner="entryOwner(e)" :place="e.locationLabel" :duplicate-id="e.duplicateId" />
        <button type="button" class="ghost remove" :title="t('buffer.remove')" @click="remove(e.reference, e.name)">
          ✕
        </button>
      </li>
    </ul>
    <p v-else class="empty muted">{{ t('buffer.empty') }}</p>
  </section>
</template>

<style scoped>
/* chaque bloc sur sa ligne ; la liste et l'invitation du tampon vide ont la même hauteur (trois rangées de tuiles),
   pour que le panneau garde sa taille avec ou sans objet */
.buffer-panel {
  --tile-width: 220px;
  --tile-height: 64px;
  --tile-gap: 6px;
  --entries-height: calc(3 * var(--tile-height) + 2 * var(--tile-gap));
  display: flex;
  flex-direction: column;
  gap: 6px;
}
/* objet glissé au-dessus : cadre blanc de 2 px, comme l'empreinte, sans changer la taille du panneau */
.buffer-panel.drop-target {
  border-color: var(--footprint);
  box-shadow: inset 0 0 0 1px var(--footprint);
}
/* tampon vide : l'invitation, centrée dans la place de la liste */
.buffer-panel > .empty {
  height: var(--entries-height);
  padding: 0;
  display: flex;
  align-items: center;
  justify-content: center;
  text-align: center;
}
.head {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 12px;
}
/* titre de panneau (.panel-title de style.css) dans la ligne d'en-tête, sans marge sous lui */
.panel-title {
  margin: 0;
}
p {
  margin: 0;
}
ul {
  list-style: none;
  margin: 0;
  padding: 0;
  display: flex;
  flex-direction: column;
  gap: 4px;
}
.notice {
  display: flex;
  align-items: center;
  gap: 10px;
}
.notice .text {
  flex: 1;
  color: #ffcc66;
}
/* trois rangées de tuiles de haut ; au-delà, la liste défile ; les colonnes s'élargissent pour remplir toute la
   largeur du panneau (des pistes fixes laissaient une bande vide à droite) */
.entries {
  display: grid;
  grid-template-columns: repeat(auto-fill, minmax(var(--tile-width), 1fr));
  grid-auto-rows: var(--tile-height);
  gap: var(--tile-gap);
  height: var(--entries-height);
  overflow-y: auto;
  align-content: start;
}
.entry {
  display: flex;
  align-items: center;
  gap: 8px;
  padding: 4px 6px;
  border: 1px solid var(--border);
  border-radius: 6px;
  cursor: grab;
}
.entry:hover {
  background: var(--panel-3);
}
</style>
