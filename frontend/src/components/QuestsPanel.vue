<script setup lang="ts">
import type { QuestAct, QuestStatus } from '../api'
import { t } from '../i18n'
import { questIcon } from '../questIcons'

/**
 * quêtes et points de passage du personnage, les cinq actes dans l'ordre (aucun si la sauvegarde est illisible) ;
 * quête choisie, détaillée dans la colonne de droite de la fiche
 */
const props = defineProps<{ quests: QuestAct[]; selectedId?: string | null }>()
/** quête choisie d'un clic (ou Entrée, Espace) sur sa ligne ; null quand on choisit de nouveau la quête choisie */
const emit = defineEmits<{ select: [id: string | null] }>()

const DIFFICULTIES = ['normal', 'nightmare', 'hell'] as const
const ROMAN = ['I', 'II', 'III', 'IV', 'V']
/** marque de chaque état : terminée, commencée, rien pour une quête pas commencée */
const MARK: Record<QuestStatus['state'], string> = { done: '✔', started: '◐', notStarted: '' }

const choose = (id: string) => emit('select', id === props.selectedId ? null : id)
const actLabel = (act: number) => t('quests.act', { act: ROMAN[act - 1] })
const waypointLabel = (active: boolean) => t(active ? 'quests.waypoint.active' : 'quests.waypoint.inactive')
</script>

<template>
  <p v-if="!quests.length" class="none muted">{{ t('quests.none') }}</p>
  <div v-else class="quests-panel">
    <table class="quests">
      <thead>
        <tr>
          <th>{{ t('quests.quest') }}</th>
          <th v-for="d in DIFFICULTIES" :key="d">{{ t(`stats.${d}`) }}</th>
        </tr>
      </thead>
      <tbody v-for="a in quests" :key="a.act">
        <tr class="act">
          <th colspan="4">{{ actLabel(a.act) }}</th>
        </tr>
        <tr
          v-for="q in a.quests"
          :key="q.id"
          :class="{ selected: q.id === selectedId }"
          tabindex="0"
          :aria-selected="q.id === selectedId"
          @click="choose(q.id)"
          @keydown.enter="choose(q.id)"
          @keydown.space.prevent="choose(q.id)"
        >
          <th class="name">
            <img v-if="questIcon(q.id)" class="quest-icon" :src="questIcon(q.id)" :alt="q.name" draggable="false" />
            {{ q.name }}
          </th>
          <td v-for="(s, i) in q.difficulties" :key="i">
            <span
              :class="['state', s.state]"
              role="img"
              :title="t(`quests.state.${s.state}`)"
              :aria-label="t(`quests.state.${s.state}`)"
              >{{ MARK[s.state] }}</span
            >
            <span
              v-if="s.reward"
              class="reward"
              role="img"
              :title="t(`quests.reward.${s.reward}`)"
              :aria-label="t(`quests.reward.${s.reward}`)"
              >★</span
            >
          </td>
        </tr>
      </tbody>
    </table>
    <table class="waypoints">
      <thead>
        <tr>
          <th>{{ t('quests.waypoints') }}</th>
          <th v-for="d in DIFFICULTIES" :key="d">{{ t(`stats.${d}`) }}</th>
        </tr>
      </thead>
      <tbody v-for="a in quests" :key="a.act">
        <tr class="act">
          <th colspan="4">{{ actLabel(a.act) }}</th>
        </tr>
        <tr v-for="wp in a.waypoints" :key="wp.name">
          <th class="name">{{ wp.name }}</th>
          <td v-for="(on, i) in wp.active" :key="i">
            <span
              :class="['state', { done: on }]"
              role="img"
              :title="waypointLabel(on)"
              :aria-label="waypointLabel(on)"
              >{{ on ? '✔' : '' }}</span
            >
          </td>
        </tr>
      </tbody>
    </table>
  </div>
</template>

<style scoped>
/* deux grilles au style des tableaux de statistiques, chacune encadrée comme un panneau de la fiche (.panel : fond,
   bordure, rayon, marge intérieure), côte à côte quand le panneau a la place pour les deux (2 × (360 + cadre) + 16 =
   788 px), l'une sous l'autre sinon : le retour à la ligne suit la largeur du panneau, pas celle de la fenêtre. Base de
   360 px (340 avant l'icône de 36 px) : la colonne des noms garde sa largeur au seuil. Même base et même plafond
   (620 px de contenu) pour les deux : elles ont toujours la même largeur, et leurs colonnes des difficultés, de largeur
   relative, restent alignées d'une grille à l'autre. Bordures séparées (espacement nul) : seules elles gardent le
   rayon du cadre */
.quests-panel {
  display: flex;
  flex-wrap: wrap;
  align-items: flex-start;
  gap: 16px;
}
table {
  flex: 1 1 calc(360px + var(--panel-frame));
  width: 100%;
  max-width: calc(620px + var(--panel-frame));
  border-collapse: separate;
  border-spacing: 0;
  table-layout: fixed;
  font-size: 12.5px;
  background: var(--panel);
  border: 1px solid var(--border);
  border-radius: var(--radius);
  padding: 10px 12px;
}
tr > :not(:first-child) {
  width: 18%;
}
th,
td {
  padding: 2px 4px;
  font-weight: normal;
  vertical-align: middle;
}
thead th {
  font-size: 11px;
  color: var(--muted);
  text-align: center;
}
thead th:first-child {
  text-align: left;
  text-transform: uppercase;
  letter-spacing: 0.08em;
}
/* titre d'un acte : comme les titres de groupe de la fiche */
.act th {
  padding-top: 10px;
  text-align: left;
  font-family: Georgia, serif;
  color: var(--gold);
  border-bottom: 1px solid var(--border);
}
.name {
  text-align: left;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}
/* icône de 36 px : elle fixe la hauteur d'une ligne de quête (40 px avec la marge intérieure), le nom et les marques
   des difficultés restent centrés verticalement sur elle */
.quest-icon {
  width: 36px;
  height: 36px;
  margin-right: 6px;
  vertical-align: middle;
}
td {
  text-align: center;
  white-space: nowrap;
}
tbody tr:not(.act):hover {
  background: var(--panel-3);
}
/* terminée (ou point de passage activé) : texte ; commencée : discrète ; récompense à prendre : jaune des avis */
.state.done {
  color: var(--text);
}
.state.started {
  color: var(--muted);
}
.reward {
  margin-left: 4px;
  color: #ffcc66;
  cursor: help;
}
.state {
  cursor: help;
}
.none {
  margin: 2px 4px;
}
/* quête choisie, détaillée dans la colonne de droite : le fond des lignes survolées, un filet d'or (choisi) à gauche */
tbody tr[tabindex] {
  cursor: pointer;
}
tbody tr.selected {
  background: var(--panel-3);
}
tbody tr.selected > :first-child {
  box-shadow: inset 2px 0 0 var(--gold);
}
</style>
