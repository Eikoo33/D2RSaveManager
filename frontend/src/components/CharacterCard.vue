<script setup lang="ts">
/**
 * Carte d'un personnage : portrait, nom teinté par la classe, classe et niveau, badges d'état, date de la sauvegarde.
 * Sélectionnable (case à cocher au survol) et déplaçable dans l'onglet Characters ; sans ces options, en lecture
 * seule (personnages d'une sauvegarde). Le parent décide de ce que font le clic, la coche et le glisser.
 */
import type { CharacterInfo } from '../api'
import { isMule } from '../store'
import { formatDate, t, tCount } from '../i18n'
import { CLASS_COLOR, CLASS_IMAGE, classColor } from '../classIcons'
import HomonymBadge from './HomonymBadge.vue'
import HardcoreBanner from './HardcoreBanner.vue'

defineProps<{
  character: CharacterInfo
  /** case à cocher de sélection */
  selectable?: boolean
  /** la carte peut être glissée (vers un dossier) */
  draggable?: boolean
  selected?: boolean
  /** sa fiche est ouverte */
  open?: boolean
}>()

defineEmits<{
  click: [event: MouseEvent]
  /** clic sur la case à cocher */
  toggle: [event: MouseEvent]
  dragstart: [event: DragEvent]
}>()
</script>

<template>
  <article
    class="card"
    :class="{ 'hover-check-host': selectable, selected, open, hardcore: character.hardcore }"
    :draggable="draggable"
    @dragstart="$emit('dragstart', $event)"
    @click="$emit('click', $event)"
  >
    <!-- hardcore : le bandeau rouge du jeu, suspendu au coin haut droit (il remplace la pastille « HC ») -->
    <HardcoreBanner v-if="character.hardcore" />
    <label v-if="selectable" class="check hover-check" @click.stop>
      <input type="checkbox" :checked="selected" @click="$emit('toggle', $event)" />
    </label>
    <img
      v-if="CLASS_IMAGE[character.classId]"
      class="avatar"
      :src="CLASS_IMAGE[character.classId]"
      :alt="character.className"
      :title="character.className"
      :style="{ borderColor: CLASS_COLOR[character.classId] }"
      draggable="false"
    />
    <div v-else class="avatar" aria-hidden="true" :style="{ color: CLASS_COLOR[character.classId] }">
      {{ character.className.slice(0, 2) }}
    </div>
    <div class="info">
      <div class="name" :style="{ color: classColor(character.classId) }">{{ character.name }}</div>
      <div class="muted">{{ character.className }} · {{ t('chars.level', { n: character.level }) }}</div>
      <div class="tags">
        <span v-if="isMule(character.name)" class="badge mule">{{ t('mule.badge') }}</span>
        <!-- badge propre au parent (place libre d'une mule) -->
        <slot />
        <span v-if="character.hardcore && character.dead" class="badge dead">{{ t('dead') }}</span>
        <span v-if="character.ladder" class="badge">{{ t('ladder') }}</span>
        <span v-if="character.gameVersion === 3" class="badge" :title="t('rotwTitle')">{{ t('rotw') }}</span>
        <span v-if="character.error" class="badge warn" :title="character.error">{{ t('partial') }}</span>
        <HomonymBadge v-if="character.homonymFolders.length" :folders="character.homonymFolders" />
        <span class="badge">{{ tCount('count.items', character.itemCount, { n: character.itemCount }) }}</span>
      </div>
      <div class="date faint">{{ formatDate(character.lastModified) }}</div>
    </div>
  </article>
</template>

<style scoped>
.card {
  position: relative;
  display: flex;
  gap: 12px;
  padding: 12px;
  border-radius: var(--radius);
  background: linear-gradient(180deg, var(--panel-2), var(--panel));
  border: 1px solid var(--border);
  cursor: pointer;
  user-select: none;
  transition:
    border-color 0.12s,
    transform 0.12s,
    box-shadow 0.12s;
}
.card:hover {
  border-color: var(--border-strong);
  transform: translateY(-1px);
  box-shadow: 0 6px 18px rgba(0, 0, 0, 0.35);
}
.card.selected {
  border-color: var(--gold);
  background: linear-gradient(180deg, #2c2218, #1d1712);
}
.card.open {
  box-shadow: 0 0 0 1px var(--gold-dim) inset;
}
.check {
  position: absolute;
  top: 8px;
  right: 8px;
}
/* bandeau hardcore : collé au bord haut, à 8 px du bord droit ; la case à cocher passe à sa gauche */
.hc-banner {
  position: absolute;
  top: -1px;
  right: 8px;
  width: 20px;
  height: 28px;
}
.card.hardcore .check {
  right: 34px;
}
.check input {
  width: 16px;
  height: 16px;
  accent-color: var(--gold);
  cursor: pointer;
}
.avatar {
  width: 44px;
  height: 44px;
  flex: none;
  display: grid;
  place-items: center;
  font-family: Georgia, serif;
  font-size: 17px;
  font-weight: 700;
  border-radius: 8px;
  background: radial-gradient(circle at 30% 30%, #3a2d20, #19140f);
  border: 1px solid var(--border-strong);
}
img.avatar {
  object-fit: cover;
  background: #000;
}
.info {
  min-width: 0;
  flex: 1;
}
.name {
  font-family: Georgia, serif;
  font-size: 15.5px;
  font-weight: 600;
  color: var(--gold);
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
  padding-right: 18px;
}
/* ni la case à cocher ni le bandeau ne couvrent le nom */
.card.hardcore .name {
  padding-right: 44px;
}
.tags {
  display: flex;
  flex-wrap: wrap;
  gap: 4px;
  margin-top: 6px;
}
.date {
  font-size: 11.5px;
  margin-top: 6px;
}
</style>
