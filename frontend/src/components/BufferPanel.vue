<script setup lang="ts">
import { computed, ref, watch } from 'vue'
import type { BufferedItem, BufferReference, CharacterInfo, StashInfo } from '../api'
import { confirmDialog } from '../dialogs'
import { t } from '../i18n'
import { endItemDrag, startItemDrag } from '../itemDrag'
import { closeNotice, emptyBuffer, followBuffer, moveBuffer, takeOutOfBuffer } from '../moveBuffer'
import { qualityClass } from '../store'
import ItemTooltip from './ItemTooltip.vue'
import ItemTypeIcon from './ItemTypeIcon.vue'

/**
 * Panneau du tampon de l'onglet Transfert : les objets mis de côté (ils restent dans leur sauvegarde), en tuiles
 * (image, nom, propriétaire et place) ; la fiche de la tuile cliquée s'affiche dans la colonne de droite. Un objet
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
}>()

/** échec de la dernière action du panneau (retirer, vider) */
const refusal = ref<string | null>(null)

followBuffer()

/** référence de l'objet dont la fiche est montrée */
const chosenReference = ref<BufferReference | null>(null)
const chosen = computed(() => moveBuffer.entries.find((e) => e.reference === chosenReference.value))
// l'objet choisi quitte le tampon : sa fiche aussi, même s'il y revient plus tard
watch(chosen, (entry) => {
  if (!entry) chosenReference.value = null
})

/** nom du propriétaire, comme dans les listes de propriétaires ; son id tant qu'il n'est pas lu */
function ownerLabel(entry: BufferedItem) {
  const o = [...props.characters, ...props.stashes].find((o) => o.id === entry.ownerId)
  if (!o) return entry.ownerId
  return o.archived ? t('itemMove.archivedOwner', { name: o.name, folder: o.folder }) : o.name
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

function dragStart(e: DragEvent, entry: BufferedItem) {
  startItemDrag(e, entry.itemId, entry.invWidth, entry.invHeight, entry.equipSlots)
  emit('drag', entry)
}
</script>

<template>
  <section class="buffer-panel panel" @dragover.prevent @drop.prevent="emit('drop')">
    <div class="head">
      <div class="panel-title">{{ t('buffer.title', { n: moveBuffer.entries.length }) }}</div>
      <button
        v-if="moveBuffer.entries.length > 0 || moveBuffer.unverified.length > 0"
        type="button"
        class="small clear"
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
          @click="remove(n.reference!, n.name)"
        >
          {{ t('buffer.remove') }}
        </button>
        <button type="button" class="ghost close" :title="t('close')" @click="closeNotice(n.key)">✕</button>
      </li>
    </ul>
    <div v-if="moveBuffer.entries.length > 0" class="content">
      <ul class="entries">
        <li
          v-for="e in moveBuffer.entries"
          :key="e.reference"
          class="entry"
          :class="{ sel: e.reference === chosenReference }"
          draggable="true"
          @click="chosenReference = e.reference"
          @dragstart="dragStart($event, e)"
          @dragend="endItemDrag"
        >
          <ItemTypeIcon :item="e.item" />
          <span class="text">
            <span class="name" :class="qualityClass(e.item.quality, e.item.runeword)">{{ e.item.name }}</span>
            <span class="where muted">{{ ownerLabel(e) }} · {{ e.locationLabel }}</span>
          </span>
          <button
            type="button"
            class="ghost remove"
            :title="t('buffer.remove')"
            @click.stop="remove(e.reference, e.name)"
          >
            ✕
          </button>
        </li>
      </ul>
      <div class="card">
        <ItemTooltip v-if="chosen" :item="chosen.item" />
        <p v-else class="pick-hint muted">{{ t('buffer.pickHint') }}</p>
      </div>
    </div>
    <p v-else class="empty muted">{{ t('buffer.empty') }}</p>
  </section>
</template>

<style scoped>
/* chaque bloc sur sa ligne ; tampon vide : le titre et l'invitation sur une seule ligne */
.buffer-panel {
  display: flex;
  flex-wrap: wrap;
  align-items: baseline;
  gap: 6px 16px;
}
.buffer-panel > * {
  flex: 1 1 100%;
}
.buffer-panel > .head:has(+ .empty) {
  flex: 0 0 auto;
}
.buffer-panel > .empty {
  flex: 1 1 auto;
  padding: 0;
  text-align: left;
}
.head {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 12px;
}
.panel-title {
  font-size: 11.5px;
  text-transform: uppercase;
  letter-spacing: 0.08em;
  color: var(--muted);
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
/* les tuiles à gauche, la colonne de la fiche toujours réservée à droite */
.content {
  --tile-width: 220px;
  --tile-height: 64px;
  --tile-gap: 6px;
  --card-width: 360px;
  display: flex;
  align-items: flex-start;
  gap: 16px;
}
/* au moins trois rangées de tuiles de haut ; au-delà, la liste défile ; les colonnes s'élargissent
   pour remplir toute la largeur avant la fiche (des pistes fixes laissaient une bande vide à droite) */
.entries {
  flex: 1;
  min-width: 0;
  display: grid;
  grid-template-columns: repeat(auto-fill, minmax(var(--tile-width), 1fr));
  grid-auto-rows: var(--tile-height);
  gap: var(--tile-gap);
  height: calc(3 * var(--tile-height) + 2 * var(--tile-gap));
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
/* objet dont la fiche est montrée : même marque que l'objet affiché des listes */
.entry.sel {
  border-color: var(--gold-dim);
  background: #2a2118;
}
.entry .text {
  display: flex;
  flex-direction: column;
  flex: 1;
  min-width: 0;
}
.entry .name,
.entry .where {
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}
.card {
  flex: none;
  width: var(--card-width);
}
</style>
