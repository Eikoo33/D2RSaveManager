import type { ClassValue } from 'vue'
import type { DamageKind, DamageLine, SkillHit, SkillValues } from './api'
import type SourcedValue from './components/character-sheet/statistics/SourcedValue.vue'
import { COLORED_BY_ATTACK, damageColor, damageName, damageValue } from './damageText'
import { formatNumber, tItem } from './i18n'

/**
 * Rows of the values of a skill: those of its card (`SelectedSkillCard`), and the shorter ones of the summary of the
 * Overview (`OverviewSummary`). Their names are in the language of the items.
 */

/** row of a value: what `SourcedValue` takes, a value without a detail having a null total */
export type SkillRow = {
  label: string
  text: string
  tone: ClassValue
  detail: Pick<InstanceType<typeof SourcedValue>['$props'], 'lines' | 'damage' | 'total' | 'enhanced'>
}
/** rows of a weapon under its name, or rows alone */
export type SkillSection = { weapon?: { name: string; itemId: string }; rows: SkillRow[] }

/** what gives its colour to the damage of the hits */
export interface HitColours {
  skillId: number
  /** Enchant is active (`isEnchanted`) */
  enchanted?: boolean
  /** damage of the normal attack (`attackDamage`), for the skills of `COLORED_BY_ATTACK` */
  attack: DamageLine[]
}

const damageRow = (label: string, lines: DamageLine[], enchanted?: boolean): SkillRow => ({
  label,
  ...damageValue(lines, enchanted),
})
const attackRatingRow = ({ value, sources }: NonNullable<SkillHit['attackRating']>): SkillRow => {
  const base = sources.reduce((sum, l) => (l.kind === 'base' ? sum + l.value : sum), 0)
  return {
    label: tItem('stats.attackRating'),
    text: formatNumber(value),
    tone: { raised: value > base },
    detail: { lines: sources, total: value, enhanced: 'attackRating' },
  }
}
/** a skill of `COLORED_BY_ATTACK` has the colour of the normal attack, or of its own lines when the attack has none */
const hitDamageRow = (lines: DamageLine[], { skillId, enchanted, attack }: HitColours): SkillRow => {
  const row = damageRow(tItem('stats.damage.total'), lines, enchanted)
  const attackTone = COLORED_BY_ATTACK.includes(skillId) ? damageColor(attack, enchanted) : []
  return attackTone.length ? { ...row, tone: attackTone } : row
}
/** attack rating and damage of a hit, each one alone in its list, or no row without its value */
const hitRows = (hit: SkillHit, colours: HitColours) => ({
  attackRating: hit.attackRating ? [attackRatingRow(hit.attackRating)] : [],
  damage: hit.damage?.length ? [hitDamageRow(hit.damage, colours)] : [],
})

/** name of a type of damage, without the duration of the poison */
const typeName = (kind: DamageKind) => tItem(`stats.damage.${kind}`)
/** part of the physical damage dealt as another type; `from`: what stands before the arrow */
const convertedRows = ({ converted }: SkillValues, from = ''): SkillRow[] =>
  converted
    ? [
        {
          label: `${from}→ ${typeName(converted.kind)}`,
          text: tItem('stats.percent', { n: formatNumber(converted.percent) }),
          tone: damageColor([converted]),
          detail: { total: null },
        },
      ]
    : []
/** damage that is not the one of a hit: of the skill itself, per second, then by type */
const spellRows = ({ ownDamage, perSecond, damage }: SkillValues): SkillRow[] => [
  ...(ownDamage ? [damageRow(tItem('stats.damage.own'), [ownDamage])] : []),
  ...(perSecond ? [damageRow(tItem('stats.damage.perSecond', { damage: typeName(perSecond.kind) }), [perSecond])] : []),
  ...damage.map((d) =>
    damageRow(perSecond ? tItem('stats.damage.atOnce', { damage: typeName(d.kind) }) : damageName(d), [d]),
  ),
]

/** rows of the card of a skill: those of each hit, under the name of its weapon when there are two, then the others */
export const cardSections = (values: SkillValues, colours: HitColours): SkillSection[] => {
  const twoWeapons = values.hits.length > 1
  return [
    ...values.hits.map((hit) => {
      const { attackRating, damage } = hitRows(hit, colours)
      return {
        weapon: twoWeapons ? { name: hit.name!, itemId: hit.itemId! } : undefined,
        rows: [...attackRating, ...damage],
      }
    }),
    { rows: [...convertedRows(values, `${typeName('physical')} `), ...spellRows(values)] },
  ].filter((section) => section.rows.length)
}

/**
 * rows of a skill in the summary, the same values as on its card with fewer words. Two weapons: one attack rating when
 * both have the same, otherwise one for each, then the damage of each one under its name. A spell that has a single
 * type of damage: its colour tells the type
 */
export const summaryRows = (values: SkillValues, colours: HitColours): SkillRow[] => {
  const { hits, damage, perSecond } = values
  const twoWeapons = hits.length > 1
  const weapons = hits.map((hit) => ({ name: hit.name!, ...hitRows(hit, colours) }))
  const ratings = weapons.flatMap(({ name, attackRating }) => attackRating.map((row) => ({ name, row })))
  const shared = ratings.every(({ row }) => row.text === ratings[0]!.row.text)
  return [
    ...(shared
      ? ratings.slice(0, 1).map(({ row }) => row)
      : ratings.map(({ name, row }) => ({ ...row, label: `${row.label} (${name})` }))),
    ...weapons.flatMap(({ name, damage }) => damage.map((row) => (twoWeapons ? { ...row, label: name } : row))),
    ...convertedRows(values),
    ...(damage.length === 1 && !perSecond
      ? [...spellRows({ ...values, damage: [] }), damageRow(tItem('stats.damage.total'), damage)]
      : spellRows(values)),
  ]
}
