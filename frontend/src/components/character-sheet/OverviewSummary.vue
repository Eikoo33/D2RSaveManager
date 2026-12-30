<script setup lang="ts">
import { computed, type ClassValue } from 'vue'
import type { CharacterStats, ValueWithSkills } from '../../api'
import { attackDamage, isEnchanted } from '../../damageText'
import { formatNumber, levelText, t, tItem } from '../../i18n'
import type { SkillCard } from '../../skillCards'
import { summaryRows } from '../../skillRows'
import { capped, change } from '../../statTone'

/**
 * Summary of the key values of a character, under the grids of the Overview: survival, resistances in Hell, skill of
 * each button, speeds and luck. The values are those of the Character tab with the weapon set shown: with the skills
 * when they change one, otherwise with the items. Read only: neither a click nor a detail by source.
 * The titles are in the language of the interface, the rows in the one of the items.
 */
const props = defineProps<{
  stats: CharacterStats
  /** weapon set shown (0 = I, 1 = II), chosen in the sheet */
  weaponSet: number
  /** skills of the left and of the right button with this weapon set (`characterSkillCards`) */
  cards: SkillCard<string>[]
}>()

type Row = { label: string; text: string; tone?: ClassValue }
type Part = { title: string; skill?: { name: string; level: number | null; raised: boolean }; rows: Row[] }

const items = computed(() => props.stats.equipped[props.weaponSet]!)
const skills = computed(() => props.stats.withSkills[props.weaponSet])
const percent = (n: number) => tItem('stats.percent', { n: formatNumber(n) })

/** value with the skills, coloured against the one with the items, or the latter, coloured against the base */
const survivalRow = (
  key: 'life' | 'mana' | 'defense',
  base: number,
  withItems: number,
  withSkills?: ValueWithSkills | null,
): Row => ({
  label: tItem(`stats.${key}`),
  text: formatNumber(withSkills?.value ?? withItems),
  tone: withSkills ? change(withSkills.value, withItems) : change(withItems, base),
})
const survival = computed(() => {
  const { base, defense } = props.stats
  const worn = defense[props.weaponSet]!
  return [
    survivalRow('life', base.life, items.value.life, skills.value?.life),
    // only a mercenary has no mana
    survivalRow('mana', base.mana!, items.value.mana!, skills.value?.mana),
    survivalRow('defense', worn.base, worn.withItems, skills.value?.defense),
  ]
})

/** index of Hell in the values of a resistance */
const HELL = 2
const resistances = computed(() =>
  (['fire', 'cold', 'lightning', 'poison'] as const).map((key): Row => {
    const value = skills.value?.resistances[key]?.[HELL]!.value ?? items.value.resistances[key][HELL]!
    const max = skills.value?.maxResistances[key]?.value ?? items.value.maxResistances[key]
    return {
      label: tItem(`skills.element.${key}`),
      text: percent(value),
      tone: { lowered: value < 0, ...capped(value, max) },
    }
  }),
)

const speeds = computed(() =>
  (['attackSpeed', 'castRate', 'runWalk', 'magicFind'] as const).map((key): Row => {
    const value = items.value[key]
    return { label: tItem(`overview.${key}`), text: `${value < 0 ? '' : '+'}${percent(value)}` }
  }),
)

const buttons = computed(() => {
  const enchanted = isEnchanted(props.stats.timedSkills[props.weaponSet]!)
  const attack = attackDamage(props.stats, props.weaponSet)
  return props.cards.map(({ skill, button: { level, values } }, i): Part => ({
    title: t(i ? 'overview.rightButton' : 'overview.leftButton'),
    skill: { name: skill.name, level, raised: level !== null && level > skill.base },
    rows: summaryRows(values, { skillId: skill.id, enchanted, attack }),
  }))
})

const parts = computed<Part[]>(() => [
  { title: t('overview.survival'), rows: survival.value },
  { title: t('overview.hellResistances'), rows: resistances.value },
  ...buttons.value,
  { title: t('overview.speeds'), rows: speeds.value },
])
</script>

<template>
  <section class="overview-summary panel" :aria-label="t('overview.summary')">
    <div v-for="part in parts" :key="part.title" class="part" :class="{ button: part.skill }">
      <h4 class="panel-title">{{ part.title }}</h4>
      <p v-if="part.skill" class="row skill">
        <span class="name">{{ part.skill.name }}</span>{{ ' '
        }}<span v-if="part.skill.level !== null" class="level" :class="{ raised: part.skill.raised }">{{
          levelText(part.skill.level)
        }}</span>
      </p>
      <dl v-if="part.rows.length">
        <!-- by its index: two weapons can have the same name -->
        <div v-for="(r, i) in part.rows" :key="i" class="row">
          <dt>{{ r.label }}</dt>
          <dd :class="r.tone">{{ r.text }}</dd>
        </div>
      </dl>
    </div>
  </section>
</template>

<style scoped>
/* the parts side by side, on one row from about 600 px: the width beside the dolls in a window of 1440 px. They wrap in
   a narrower block. The rows are low: five of them hold without scrolling in a window of 1610 × 900. The buttons take
   most of the free width, for the names of the weapons. The thin line on the left of a part is out of the block for the
   first one of each row */
.overview-summary {
  display: flex;
  flex-wrap: wrap;
  min-width: 0;
  padding: 0;
  overflow: hidden;
}
.part {
  flex: 0.2 1 80px;
  min-width: min-content;
  /* alone on its row, its values stay close to their names */
  max-width: 260px;
  margin-left: -1px;
  padding: 7px 8px 4px;
  border-left: 1px solid var(--border);
}
.part.button {
  flex: 1 1 134px;
}
.part:last-child {
  flex: 0.2 1 130px;
}
.panel-title {
  margin: 0 0 2px;
  font-size: 11.5px;
  letter-spacing: 0.08em;
  white-space: nowrap;
}
dl,
.skill {
  margin: 0;
}
.row {
  display: flex;
  justify-content: space-between;
  gap: 8px;
  font-size: 12px;
  line-height: 17px;
}
/* a long name goes on under itself; a value always stays whole */
dt,
.name {
  overflow-wrap: break-word;
}
dt {
  color: var(--muted);
}
dd,
.level {
  margin: 0;
  white-space: nowrap;
  font-weight: 600;
}
.name {
  font-weight: 600;
}
/* colours of the Character tab */
.raised {
  color: var(--blue);
}
.lowered {
  color: var(--red);
}
.capped {
  color: var(--gold);
}
</style>
