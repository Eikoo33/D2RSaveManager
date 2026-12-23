<script setup lang="ts">
import { computed } from 'vue'
import type { QuestAct, QuestStatus } from '../api'
import { t } from '../i18n'
import { questIcon } from '../questIcons'
import ViewSelector from './ViewSelector.vue'

/** view of the tab: the quests or the waypoints */
export type QuestView = 'quests' | 'waypoints'

/**
 * Quests or waypoints of the character, one view at a time, a block per act (none if the save is unreadable): what is
 * done is dimmed, what is left stands out. The chosen quest is detailed in the right column of the sheet.
 */
const props = defineProps<{ quests: QuestAct[]; selectedId?: string | null }>()
/** quest chosen with a click (or Enter, Space) on its row; null when the chosen quest is chosen again */
const emit = defineEmits<{ select: [id: string | null] }>()
const view = defineModel<QuestView>('view', { required: true })

const DIFFICULTIES = ['normal', 'nightmare', 'hell'] as const
const ROMAN = ['I', 'II', 'III', 'IV', 'V']
/** mark of each state: finished, started, not started */
const MARK: Record<QuestStatus['state'], string> = { done: '✔', started: '◐', notStarted: '○' }

/** the two views, each with what is done over what there is, the three difficulties together */
const views = computed(() => {
  const states = props.quests.flatMap((a) => a.quests.flatMap((q) => q.difficulties))
  const active = props.quests.flatMap((a) => a.waypoints.flatMap((wp) => wp.active))
  const quests = { count: states.filter((s) => s.state === 'done').length, total: states.length }
  const waypoints = { count: active.filter(Boolean).length, total: active.length }
  return [
    { value: 'quests' as const, label: t('quests.quests'), ...quests },
    { value: 'waypoints' as const, label: t('quests.waypoints'), ...waypoints },
  ]
})

const choose = (id: string) => emit('select', id === props.selectedId ? null : id)
const waypointLabel = (active: boolean) => t(active ? 'quests.waypoint.active' : 'quests.waypoint.inactive')
</script>

<template>
  <p v-if="!quests.length" class="none muted">{{ t('quests.none') }}</p>
  <div v-else class="quests-panel">
    <ViewSelector v-model="view" class="choice" :label="t('quests.show')" show-label :options="views" />
    <div class="acts">
      <section v-for="a in quests" :key="a.act" class="act panel">
        <table :class="view">
          <thead>
            <tr>
              <th class="act-title">{{ t('quests.act', { act: ROMAN[a.act - 1] }) }}</th>
              <th v-for="d in DIFFICULTIES" :key="d">{{ t(`stats.${d}`) }}</th>
            </tr>
          </thead>
          <tbody v-if="view === 'quests'">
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
          <tbody v-else>
            <tr v-for="wp in a.waypoints" :key="wp.name">
              <th class="name" :title="wp.name">{{ wp.name }}</th>
              <td v-for="(on, i) in wp.active" :key="i">
                <span
                  :class="['state', on ? 'done' : 'notStarted']"
                  role="img"
                  :title="waypointLabel(on)"
                  :aria-label="waypointLabel(on)"
                  >{{ MARK[on ? 'done' : 'notStarted'] }}</span
                >
              </td>
            </tr>
          </tbody>
        </table>
      </section>
    </div>
  </div>
</template>

<style scoped>
.quests-panel {
  container: quests / inline-size;
}
.choice {
  margin-bottom: 10px;
}
/* the blocks fill a column, then the next one: two columns when there is room for two blocks of 260 px, otherwise one.
   A block is never cut between two columns */
.acts {
  columns: 260px 2;
  column-gap: 16px;
}
.act {
  break-inside: avoid;
  margin-bottom: 6px;
  padding: 4px 10px;
}
table {
  width: 100%;
  border-collapse: collapse;
  table-layout: fixed;
  font-size: 13px;
}
th,
td {
  padding: 1px 0;
  font-weight: normal;
  vertical-align: middle;
}
/* columns of the difficulties: a fixed width aligns them from one block to the other, the column of the names takes the
   rest. « Cauchemar » (55 px) goes past its column, over the empty sides of its neighbours */
thead th {
  width: 54px;
  font-size: 11px;
  color: var(--muted);
  text-align: center;
  white-space: nowrap;
}
thead .act-title {
  width: auto;
  text-align: left;
  font-size: 12.5px;
  font-weight: 600;
  color: var(--gold);
}
.name {
  text-align: left;
  line-height: 1.15;
}
/* name of a quest too long: it wraps (never cut), next to its icon, which stays centred */
.quests .name {
  position: relative;
  height: 24px;
  padding-left: 26px;
  overflow-wrap: break-word;
}
.quest-icon {
  position: absolute;
  top: 50%;
  left: 0;
  width: 20px;
  height: 20px;
  transform: translateY(-50%);
}
/* name of a waypoint: on one line, a long one ends with "…" (its tooltip gives the whole name) */
.waypoints .name {
  height: 20px;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}
.waypoints {
  font-size: 12.5px;
}
td {
  text-align: center;
  white-space: nowrap;
}
tbody tr:hover {
  background: var(--panel-3);
}
/* what is left stands out in the main text colour, a started quest in bold; what is done is dimmed; reward to collect:
   yellow of the notices */
.state {
  color: var(--text);
  cursor: help;
}
.state.started {
  font-weight: 600;
}
.state.done {
  opacity: 0.45;
}
.reward {
  margin-left: 3px;
  color: var(--warn);
  cursor: help;
}
.none {
  margin: 2px 4px;
}
/* chosen quest, detailed in the right column: the background of the hovered rows, a gold line (chosen) on the left */
tbody tr[tabindex] {
  cursor: pointer;
}
tbody tr.selected {
  background: var(--panel-3);
}
tbody tr.selected > :first-child {
  box-shadow: inset 2px 0 0 var(--gold);
}
/* two columns at their narrowest: the difficulties give some room to the names */
@container quests (width < 592px) {
  thead th {
    width: 48px;
    font-size: 10px;
  }
}
</style>
