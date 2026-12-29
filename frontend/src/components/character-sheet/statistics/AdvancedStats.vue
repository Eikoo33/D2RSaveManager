<script setup lang="ts">
import { computed } from 'vue'
import type { AdvancedStatLine, PassiveChance, PassiveSkill } from '../../../api'
import { t, tItem } from '../../../i18n'
import SourcedValue from './SourcedValue.vue'

/**
 * Advanced statistics of a wearer (character or mercenary), in the order received, or a dash without any line. They are
 * the lines of the Advanced Stats screen of the game, plus those of the auras, the chances to cast and the
 * reanimations, which the application adds. A line is the text of the game, in the language of the items. It opens
 * its detail by source like any value of the sheet; the sources of a text without a number are only named.
 * The lines that the passive skills change or add follow, under their title.
 * The last group is the one of the passive skills of a character. Its first rows give the chances of critical strike
 * and of pierce, with the text of the game and the detail of their rolls. With two weapons whose chances differ, each
 * line names its weapon, whose name opens its card. The next ones give the skills whose effect no
 * other value shows, without a detail.
 */
const props = withDefaults(
  defineProps<{
    lines: AdvancedStatLine[]
    /** lines that the skills change or add, their values with the items included */
    withSkills?: AdvancedStatLine[]
    /** chances of critical strike and of pierce, with those of the items; a mercenary has none */
    passiveChances?: PassiveChance[]
    /** passive skills whose effect no other value shows; a mercenary has none */
    passiveSkills?: PassiveSkill[]
  }>(),
  { withSkills: () => [], passiveChances: () => [], passiveSkills: () => [] },
)
/** item of a source to show (its `ItemRecord.id`), clicked in the pinned detail of a line */
const emit = defineEmits<{ pick: [itemId: string] }>()

const lists = computed(() => [
  { skilled: false, lines: props.lines },
  ...(props.withSkills.length ? [{ skilled: true, lines: props.withSkills }] : []),
])

/** names of the skills of a chance */
const skillsOf = (c: PassiveChance) =>
  c.rolls.flatMap((r) => r.sources.filter((l) => l.kind === 'skill').map((l) => l.name))
/**
 * what tells a chance from another one with the same text, before the name of its weapon, or nothing: the thrown
 * weapons, or, for two critical strikes that do not name their weapon, the skills that the other one does not have (the
 * mastery of the weapon)
 */
const precision = (c: PassiveChance) => {
  if (c.kind === 'thrownCriticalStrike') return tItem('stats.thrownWeapons')
  if (c.weapon) return ''
  const others = props.passiveChances.filter((o) => o !== c && o.kind === c.kind)
  if (!others.length) return ''
  const shared = others.flatMap(skillsOf)
  return skillsOf(c)
    .filter((name) => !shared.includes(name))
    .join(', ')
}
const chances = computed(() => props.passiveChances.map((chance) => ({ ...chance, precision: precision(chance) })))
</script>

<template>
  <template v-for="list in lists" :key="String(list.skilled)">
    <h5 v-if="list.skilled">{{ t('stats.withSkills') }}</h5>
    <ul v-if="list.lines.length">
      <li v-for="l in list.lines" :key="`${l.stat}:${l.layer}`">
        <SourcedValue tag="span" :lines="l.sources" :total="l.numbered ? l.value : null" @pick="emit('pick', $event)">{{
          l.text
        }}</SourcedValue>
      </li>
    </ul>
    <p v-else class="none faint">—</p>
  </template>
  <template v-if="chances.length || passiveSkills.length">
    <h5>{{ t('stats.passiveSkills') }}</h5>
    <ul>
      <!-- two critical strikes have the same kind: the place of a chance is its key. The name of a weapon takes its own
           click and focus: they do not pin the detail of the row -->
      <li v-for="(c, i) in chances" :key="i">
        <SourcedValue
          tag="span"
          :rolls="c.rolls"
          :total="c.value"
          :weapon="c.weapon?.name"
          @pick="emit('pick', $event)"
        >
          <template #default>{{ c.text }}</template>
          <template v-if="c.precision || c.weapon" #after
            >{{ ' ' }}<span class="precision"
              >({{ c.precision }}<template v-if="c.weapon"
                >{{ c.precision && ', ' }}<button
                  type="button"
                  class="link"
                  @focusin.stop
                  @click.stop="emit('pick', c.weapon.itemId)"
                  >{{ c.weapon.name }}</button
                ></template
              >)</span
            ></template
          >
        </SourcedValue>
      </li>
      <li v-for="s in passiveSkills" :key="s.skillId" class="passive">
        <span class="skill">{{ tItem('stats.source.skill', { name: s.name, level: s.level }) }}</span>
        <span class="given">
          <span v-for="line in s.lines" :key="line">{{ line }}</span>
        </span>
      </li>
    </ul>
  </template>
</template>

<style scoped>
/* title of a group of the skills, like the header of a table of statistics */
h5 {
  margin: 8px 4px 2px;
  font-size: 11px;
  font-weight: normal;
  color: var(--muted);
}
ul {
  margin: 0;
  padding: 0;
  list-style: none;
  font-size: 12.5px;
}
/* the whole row opens the detail; a long text goes on under itself, and the sheet never scrolls sideways */
li > * {
  display: block;
  padding: 2px 4px;
}
/* the detail opens under the start of the text, which is on the left */
li :deep(.sources) {
  right: auto;
  left: 0;
}
/* the skill on the left, what it gives on the right, or under it when both do not fit on the row */
.passive {
  display: flex;
  flex-wrap: wrap;
  justify-content: space-between;
}
.given {
  margin-left: auto;
  text-align: right;
}
.given > * {
  display: block;
}
/* what tells two chances with the same text apart */
.precision {
  color: var(--muted);
}
/* name of a weapon: a link underlined at rest, like in the main statistics */
.precision .link {
  text-decoration-color: var(--gold-deep);
}
.none {
  margin: 2px 4px;
}
</style>
