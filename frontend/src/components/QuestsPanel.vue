<script setup lang="ts">
import type { QuestAct, QuestStatus } from '../api'
import { t } from '../i18n'
import { questIcon } from '../questIcons'

/**
 * quests and waypoints of the character, the five acts in order (none if the save is unreadable); chosen quest,
 * detailed in the right column of the sheet
 */
const props = defineProps<{ quests: QuestAct[]; selectedId?: string | null }>()
/** quest chosen with a click (or Enter, Space) on its row; null when the chosen quest is chosen again */
const emit = defineEmits<{ select: [id: string | null] }>()

const DIFFICULTIES = ['normal', 'nightmare', 'hell'] as const
const ROMAN = ['I', 'II', 'III', 'IV', 'V']
/** mark of each state: finished, started, nothing for a quest not started */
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
/* two grids in the style of the statistics tables, each framed like a panel of the sheet (.panel: background, border,
   radius, padding), side by side when the panel has room for both (2 × (340 + frame) + 16 = 748 px), otherwise one
   under the other: the wrapping follows the width of the panel, not the one of the window. Base of 340 px (360 before
   Q13): at the threshold, the column of the names keeps 148 px and no name takes more than two lines. Same base and
   same maximum (620 px of content) for both: they always have the same width. Separate borders (no spacing): only they
   keep the radius of the frame */
.quests-panel {
  display: flex;
  flex-wrap: wrap;
  align-items: flex-start;
  gap: 16px;
}
table {
  flex: 1 1 calc(340px + var(--panel-frame));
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
/* columns of the difficulties: the width of their widest content, the header « Cauchemar » (55 px at 11 px; "Nightmare"
   52) in front of "✔ ★" (26 px), plus the padding; a fixed width aligns them from one grid to the other, the column of
   the names takes the rest */
tr > :not(:first-child) {
  width: 64px;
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
/* title of an act: like the group titles of the sheet */
.act th {
  padding-top: 10px;
  text-align: left;
  font-family: var(--display);
  font-weight: 600;
  color: var(--gold);
  border-bottom: 1px solid var(--border);
}
.name {
  text-align: left;
}
/* name too long: it wraps (never cut). The icon of 36 px, placed in the left margin of the cell and centred vertically,
   stays next to the name over its full height; a quest row is at least 40 px high (icon and padding), the name and the
   marks of the difficulties stay centred vertically */
.quests .name {
  position: relative;
  height: 40px;
  padding-left: 46px;
}
.quest-icon {
  position: absolute;
  top: 50%;
  left: 4px;
  width: 36px;
  height: 36px;
  transform: translateY(-50%);
}
td {
  text-align: center;
  white-space: nowrap;
}
tbody tr:not(.act):hover {
  background: var(--panel-3);
}
/* finished (or waypoint activated): text; started: discreet; reward to collect: yellow of the notices */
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
</style>
