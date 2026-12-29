<script setup lang="ts">
import { computed } from 'vue'
import type { QuestAct, QuestStatus } from '../../api'
import { t, type Key } from '../../i18n'
import { questIcon } from '../../questIcons'
import BackButton from '../common/BackButton.vue'
import type { QuestView } from './QuestsPanel.vue'

/**
 * right column of the Quests and waypoints tab: the summary (rewards to collect, unfinished quests, by difficulty) or
 * the detail of the chosen quest, then the legend of the view shown in the tab
 */
const props = defineProps<{ quests: QuestAct[]; selectedId: string | null; view: QuestView }>()
/** back to the summary */
const emit = defineEmits<{ back: [] }>()

const DIFFICULTIES = ['normal', 'nightmare', 'hell'] as const
const ROMAN = ['I', 'II', 'III', 'IV', 'V']
/** mark of each unfinished state, as in the blocks of the acts */
const MARK: Record<Exclude<QuestStatus['state'], 'done'>, string> = { started: '◐', notStarted: '○' }

/** legend of the marks of each view, in their colour; decorative, the text says them */
const DONE = { class: ['state', 'done'], mark: '✔' }
const LEFT = { class: ['state', 'notStarted'], mark: MARK.notStarted }
const LEGEND = {
  quests: [
    { ...DONE, label: 'quests.state.done' },
    { class: ['state', 'started'], mark: MARK.started, label: 'quests.state.started' },
    { ...LEFT, label: 'quests.state.notStarted' },
    { class: ['reward'], mark: '★', label: 'quests.reward.pending' },
  ],
  waypoints: [
    { ...DONE, label: 'quests.waypoint.active' },
    { ...LEFT, label: 'quests.waypoint.inactive' },
  ],
} as const

/** chosen quest and its act, none (the summary) if it is not among the quests read */
const chosen = computed(() =>
  props.quests.flatMap((a) => a.quests.filter((q) => q.id === props.selectedId).map((q) => ({ act: a.act, q }))).at(0),
)
/** state of a difficulty in words, followed by its reward to collect if there is one */
const statusText = (s: QuestStatus) =>
  [t(`quests.state.${s.state}`), ...(s.reward ? [t(`quests.reward.${s.reward}`)] : [])].join(' · ')

const all = computed(() => props.quests.flatMap((a) => a.quests))

/** quests whose reward is still to be collected, for each difficulty that has some */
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
 * unfinished quests, for each difficulty that has some; a difficulty with no quest started (never played, often Hell)
 * fits in one line: its number of quests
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
      <BackButton @click="emit('back')">{{ t('quests.summary.back') }}</BackButton>
      <div class="quest-title">
        <img class="quest-icon" :src="questIcon(chosen.q.id)" :alt="chosen.q.name" draggable="false" />
        <div>
          <h4 class="detail-name">{{ chosen.q.name }}</h4>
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
          <h5 class="sub-title">{{ t(`stats.${g.d}`) }}</h5>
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
          <h5 class="sub-title">{{ t(`stats.${g.d}`) }}</h5>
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
        <li v-for="e in LEGEND[view]" :key="e.label">
          <span :class="e.class" aria-hidden="true">{{ e.mark }}</span>{{ ' '
          }}<span class="muted">{{ t(e.label) }}</span>
        </li>
      </ul>
    </section>
  </div>
</template>

<style scoped>
/* column: the summary or the detail, then the legend in its own block */
.column,
.summary {
  display: flex;
  flex-direction: column;
  gap: 10px;
}
/* summary: two blocks one under the other; each difficulty under a small gold title, like the acts of the
   grid */
.sub-title {
  margin: 6px 0 2px;
  font-size: 12.5px;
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
/* reward: the star in the yellow of the notices of the grid, its label under the name of the quest */
.reward {
  color: var(--warn);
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
/* legend: same marks and colours as the blocks of the acts (done dimmed, ★ yellow), discreet labels, without a help
   cursor */
.legend .state {
  color: var(--text);
  cursor: default;
}
.legend .state.done {
  opacity: 0.45;
}
.all-done,
.none {
  margin: 2px 0;
  font-size: 12.5px;
}
/* detail: back to the summary, the enlarged icon next to the name and the act, what the quest gives, then one line per
   difficulty */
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
  font-size: 16px;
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
