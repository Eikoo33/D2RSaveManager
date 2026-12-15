<script setup lang="ts">
import { computed } from 'vue'
import type { QuestAct, QuestStatus } from '../api'
import { t, type Key } from '../i18n'
import { questIcon } from '../questIcons'

/**
 * colonne de droite de l'onglet Quêtes et points de passage : le résumé (récompenses à prendre, quêtes non terminées,
 * par difficulté) ou le détail de la quête choisie
 */
const props = defineProps<{ quests: QuestAct[]; selectedId: string | null }>()
/** retour au résumé */
const emit = defineEmits<{ back: [] }>()

const DIFFICULTIES = ['normal', 'nightmare', 'hell'] as const
const ROMAN = ['I', 'II', 'III', 'IV', 'V']
/** marque de chaque état non terminé ; ○ visible ici pour une quête pas commencée (case vide dans la grille) */
const MARK: Record<Exclude<QuestStatus['state'], 'done'>, string> = { started: '◐', notStarted: '○' }

/** légende des marques de la grille (✔, ◐, ★) et du résumé (○), dans leur couleur ; décoratives, le texte les dit */
const LEGEND = [
  { class: ['state', 'done'], mark: '✔', label: 'quests.legend.done' },
  { class: ['state', 'started'], mark: MARK.started, label: 'quests.state.started' },
  { class: ['state', 'notStarted'], mark: MARK.notStarted, label: 'quests.state.notStarted' },
  { class: ['reward'], mark: '★', label: 'quests.reward.pending' },
] as const

/** quête choisie et son acte, aucune (le résumé) si elle n'est pas parmi les quêtes lues */
const chosen = computed(() =>
  props.quests.flatMap((a) => a.quests.filter((q) => q.id === props.selectedId).map((q) => ({ act: a.act, q }))).at(0),
)
/** état d'une difficulté en mots, suivi de sa récompense à prendre s'il y en a une */
const statusText = (s: QuestStatus) =>
  [t(`quests.state.${s.state}`), ...(s.reward ? [t(`quests.reward.${s.reward}`)] : [])].join(' · ')

const all = computed(() => props.quests.flatMap((a) => a.quests))

/** quêtes dont la récompense reste à prendre, pour chaque difficulté qui en a */
const rewards = computed(() =>
  DIFFICULTIES.map((d, i) => ({
    d,
    lines: all.value.flatMap((q) => {
      const reward = q.difficulties[i].reward
      return reward ? [{ id: q.id, name: q.name, reward }] : []
    }),
  })).filter((g) => g.lines.length),
)

/**
 * quêtes non terminées, pour chaque difficulté qui en a ; une difficulté dont aucune quête n'est commencée (jamais
 * jouée, souvent l'Enfer) tient en une ligne : son nombre de quêtes
 */
const unfinished = computed(() =>
  DIFFICULTIES.map((d, i) => {
    const lines = all.value.flatMap((q) => {
      const state = q.difficulties[i].state
      return state === 'done' ? [] : [{ id: q.id, name: q.name, state }]
    })
    const untouched = lines.length === all.value.length && lines.every((l) => l.state === 'notStarted')
    return { d, lines, untouched }
  }).filter((g) => g.lines.length),
)
</script>

<template>
  <p v-if="!quests.length" class="none muted">{{ t('quests.none') }}</p>
  <div v-else class="column">
    <section v-if="chosen" class="quest-detail panel">
      <button class="small back" @click="emit('back')">{{ t('quests.summary.back') }}</button>
      <div class="quest-title">
        <img class="quest-icon" :src="questIcon(chosen.q.id)" :alt="chosen.q.name" draggable="false" />
        <div>
          <h4>{{ chosen.q.name }}</h4>
          <div class="act muted">{{ t('quests.act', { act: ROMAN[chosen.act - 1] }) }}</div>
        </div>
      </div>
      <p class="reward-of">{{ t(`quests.rewardOf.${chosen.q.id}` as Key) }}</p>
      <table>
        <tr v-for="(s, i) in chosen.q.difficulties" :key="i">
          <th>{{ t(`stats.${DIFFICULTIES[i]}`) }}</th>
          <td>{{ statusText(s) }}</td>
        </tr>
      </table>
    </section>
    <div v-else class="summary">
      <section class="rewards panel">
        <h4 class="panel-title">{{ t('quests.summary.rewards') }}</h4>
        <div v-for="g in rewards" :key="g.d" class="difficulty">
          <h5>{{ t(`stats.${g.d}`) }}</h5>
          <ul>
            <li v-for="l in g.lines" :key="l.id">
              <span class="reward">★</span>{{ ' ' }}<span class="name">{{ l.name }}</span>{{ ' ' }}
              <span class="what muted">{{ t(`quests.reward.${l.reward}`) }}</span>
            </li>
          </ul>
        </div>
        <p v-if="!rewards.length" class="all-done muted">{{ t('quests.summary.noReward') }}</p>
      </section>
      <section class="unfinished panel">
        <h4 class="panel-title">{{ t('quests.summary.unfinished') }}</h4>
        <div v-for="g in unfinished" :key="g.d" class="difficulty">
          <h5>{{ t(`stats.${g.d}`) }}</h5>
          <ul>
            <li v-if="g.untouched" class="untouched muted">
              {{ t('quests.summary.untouched', { count: g.lines.length }) }}
            </li>
            <template v-else>
              <li v-for="l in g.lines" :key="l.id">
                <span
                  :class="['state', l.state]"
                  role="img"
                  :title="t(`quests.state.${l.state}`)"
                  :aria-label="t(`quests.state.${l.state}`)"
                  >{{ MARK[l.state] }}</span
                >{{ ' ' }}<span class="name">{{ l.name }}</span>
              </li>
            </template>
          </ul>
        </div>
        <p v-if="!unfinished.length" class="all-done muted">{{ t('quests.summary.allDone') }}</p>
      </section>
    </div>
    <section class="legend panel">
      <h4 class="panel-title">{{ t('quests.legend') }}</h4>
      <ul>
        <li v-for="e in LEGEND" :key="e.label">
          <span :class="e.class" aria-hidden="true">{{ e.mark }}</span>{{ ' '
          }}<span class="muted">{{ t(e.label) }}</span>
        </li>
      </ul>
    </section>
  </div>
</template>

<style scoped>
/* colonne : le résumé ou le détail, puis la légende dans son propre cadre */
.column,
.summary {
  display: flex;
  flex-direction: column;
  gap: 10px;
}
/* résumé : deux panneaux encadrés l'un sous l'autre ; chaque difficulté sous un petit titre or, comme les actes de la
   grille */
h5 {
  margin: 6px 0 2px;
  font-family: Georgia, serif;
  font-size: 12.5px;
  font-weight: normal;
  color: var(--gold);
}
ul {
  margin: 0;
  padding: 0;
  list-style: none;
  font-size: 12.5px;
}
li {
  padding: 1px 0;
}
/* récompense : l'étoile au jaune des avis de la grille, son libellé sous le nom de la quête */
.reward {
  color: #ffcc66;
}
.what {
  display: block;
  padding-left: 16px;
  font-size: 11.5px;
}
.state {
  display: inline-block;
  width: 12px;
  color: var(--muted);
  cursor: help;
}
/* légende : mêmes marques et couleurs que la grille (terminée au texte, commencée et ○ discrètes, ★ jaune), libellés
   discrets, sans curseur d'aide */
.legend .state {
  cursor: default;
}
.legend .state.done {
  color: var(--text);
}
.all-done,
.none {
  margin: 2px 0;
  font-size: 12.5px;
}
/* détail : retour au résumé, l'icône agrandie à côté du nom et de l'acte, ce que donne la quête, puis une ligne par
   difficulté */
.back {
  margin-bottom: 10px;
}
.quest-title {
  display: flex;
  align-items: center;
  gap: 12px;
}
.quest-icon {
  width: 64px;
  height: 64px;
  flex: none;
}
.quest-title h4 {
  margin: 0;
  font-family: Georgia, serif;
  font-size: 16px;
  font-weight: normal;
  color: var(--gold);
}
.reward-of {
  margin: 10px 0;
  font-size: 13px;
}
table {
  width: 100%;
  border-collapse: collapse;
  font-size: 12.5px;
}
th,
td {
  padding: 3px 4px;
  text-align: left;
  vertical-align: top;
  border-top: 1px solid var(--border);
}
th {
  width: 30%;
  font-weight: normal;
  color: var(--muted);
}
</style>
