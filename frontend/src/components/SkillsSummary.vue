<script setup lang="ts">
import { computed } from 'vue'
import type { SkillBonus, SkillTrees } from '../api'
import { t, tItem, type Key } from '../i18n'
import { useSourceTone } from '../charmTones'

/**
 * right column of the Skills tab without a chosen skill: the summary, like the one of the quests. The points invested
 * by tree then their total, finally the skill bonuses from the items of the weapon set shown, each with its source
 * (item, set bonus), named like the lines of the detail of a statistic. The labels of the site (invitation to choose a
 * skill, titles of the panels, total, line without a bonus) follow the language of the interface (`t`); what comes from
 * the game (trees, texts of the bonuses, classes, sources) the one of the items (`tItem`). The name of a source item is
 * clickable: `pick` asks to show the item in the sheet; a complete set stays text. The whole line of a set bonus takes
 * the colour of the game (own bonus of an item in set green, complete set in gold), the one of a bonus from a charm its
 * colour (`useSourceTone`, as in the detail of a statistic).
 */
const props = defineProps<{ skills: SkillTrees; weaponSet: number; classId: number }>()
/** item to show (its `ItemRecord.id`) */
const emit = defineEmits<{ pick: [itemId: string] }>()

const SETS = ['I', 'II']
/** key of the name of each class, in the order of the class identifiers of the game */
const CLASSES = ['amazon', 'sorceress', 'necromancer', 'paladin', 'barbarian', 'druid', 'assassin', 'warlock']

/** points invested in each tree */
const trees = computed(() =>
  props.skills.trees.map((tree) => ({ name: tree.name, points: tree.skills.reduce((n, s) => n + s.base, 0) })),
)
const total = computed(() => trees.value.reduce((n, tree) => n + tree.points, 0))
const bonuses = computed(() => props.skills.bonuses[props.weaponSet])

/** text of a bonus by its kind; class skills name the class when it is known */
const bonusText = (b: SkillBonus) => {
  if (b.kind !== 'classSkills') return tItem(`skills.bonus.${b.kind}`, { value: b.value, target: b.target })
  const cls = CLASSES[props.classId]
  return cls
    ? tItem('skills.bonus.classSkills', { value: b.value, cls: tItem(`skills.class.${cls}` as Key) })
    : tItem('skills.bonus.anyClassSkills', { value: b.value })
}
/** source of a bonus, with the labels of the detail of a statistic */
const sourceText = (b: SkillBonus) => tItem(`stats.source.${b.source}`, { name: b.name, pieces: b.pieces })
/** set bonus: the own bonus of an item in set green, the one of a complete set in the gold of the game (ÿc4) */
const set = (b: SkillBonus) => ({ 'q-set': b.source === 'ownSetBonus', 'q-set-bonus': b.source === 'setBonus' })
/** colour of a bonus from a charm */
const tone = useSourceTone()
</script>

<template>
  <div class="summary">
    <p class="hint faint">{{ t('skills.detail.pick') }}</p>
    <section class="points panel">
      <h4 class="panel-title">{{ t('skills.summary.points') }}</h4>
      <table class="points">
        <tbody>
          <tr v-for="(tree, i) in trees" :key="i">
            <th>{{ tree.name }}</th>
            <td>{{ tree.points }}</td>
          </tr>
          <tr class="total">
            <th>{{ t('skills.summary.total') }}</th>
            <td>{{ total }}</td>
          </tr>
        </tbody>
      </table>
    </section>
    <section class="bonuses panel">
      <h4 class="panel-title">{{ t('skills.summary.bonuses', { set: SETS[weaponSet] }) }}</h4>
      <table v-if="bonuses.length" class="bonuses">
        <tbody>
          <tr v-for="(b, i) in bonuses" :key="i" :class="[set(b), tone(b.itemId)]">
            <th>{{ bonusText(b) }}</th>
            <td>
              <button v-if="b.itemId" type="button" class="link" @click="emit('pick', b.itemId)">
                {{ sourceText(b) }}
              </button>
              <template v-else>{{ sourceText(b) }}</template>
            </td>
          </tr>
        </tbody>
      </table>
      <p v-else class="none muted">{{ t('skills.summary.noBonus') }}</p>
    </section>
  </div>
</template>

<style scoped>
/* like the summary of the quests: framed panels one under the other, each under its panel title */
.summary {
  display: flex;
  flex-direction: column;
  gap: 10px;
}
.hint,
.none {
  margin: 2px 0;
  font-size: 12.5px;
}
/* lines under a thin line, like the detail of a quest; the points aligned on the right, the total in bold */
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
  font-weight: normal;
}
.points td {
  text-align: right;
  font-variant-numeric: tabular-nums;
}
.total > * {
  font-weight: 600;
}
/* bonus: the bonus in the colour of the text, its source under it, muted; an own set bonus in set green, the one of a
   complete set in the gold of the game, the one of a charm in its colour (whole line), as in the detail */
.bonuses th,
.bonuses td {
  display: block;
}
.bonuses td {
  padding-top: 0;
  border-top: 0;
  color: var(--muted);
}
.bonuses .q-set > *,
.bonuses .q-set-bonus > *,
.bonuses [class*='tone-'] > * {
  color: inherit;
}
</style>
