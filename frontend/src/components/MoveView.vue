<script setup lang="ts">
import { onMounted, ref, watch } from 'vue'
import { api, type ApiError, type CharacterInfo, type ItemRecord, type MoveDestination, type StashInfo } from '../api'
import { alertDialog } from '../dialogs'
import { t } from '../i18n'
import { unpick } from '../selection'
import { changed, store, toast } from '../store'
import MoveSelectionBar from './MoveSelectionBar.vue'
import OwnerPanel from './OwnerPanel.vue'

/**
 * Onglet Transfert : deux propriétaires côte à côte. Un objet glissé sur une case ou un emplacement, d'un panneau à
 * l'autre ou dans le même, est d'abord vérifié par l'aperçu ; il n'est déplacé que si l'aperçu l'accepte sans
 * avertissement, sinon la raison est affichée. Le jeu lancé ouvre une alerte, sans moyen de forcer.
 */
const characters = ref<CharacterInfo[]>([])
const stashes = ref<StashInfo[]>([])
const loadError = ref<string | null>(null)
/** objet saisi, jusqu'au dépôt ou à l'abandon du glisser */
const dragged = ref<ItemRecord | null>(null)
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

async function drop(dest: MoveDestination) {
  const r = dragged.value
  dragged.value = null
  warned.value = null
  refusal.value = null
  // dépôt qui ne vient pas d'un objet saisi ici (un fichier, un texte)
  if (!r) return
  try {
    const preview = await api.previewItemMove(r.id, dest)
    if (preview.warnings.length > 0) {
      warned.value = { name: r.item.name, warnings: preview.warnings.map((w) => w.message) }
      return
    }
    await api.moveItem(r.id, r.contentHash, dest)
    unpick(r.id)
    changed()
    toast(t('itemMove.doneOne', { name: r.item.name, owner: ownerName(dest.owner) }))
  } catch (e) {
    if ((e as ApiError).code === 'GAME_RUNNING') void alertDialog(t('move.gameTitle'), t('itemMove.gameText'))
    else refusal.value = t('itemMove.refused', { name: r.item.name, message: (e as Error).message })
  }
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
    <div class="panels">
      <OwnerPanel
        v-for="side in ['left', 'right']"
        :key="side"
        :characters="characters"
        :stashes="stashes"
        @drag="dragged = $event"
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
