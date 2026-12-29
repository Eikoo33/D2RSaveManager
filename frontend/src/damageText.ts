import type { DamageKind, DamageLine, TimedSkillOption } from './api'
import { formatNumber, formatRange, tItem } from './i18n'

/** Texts and colours of a damage, on the statistics of a wearer and on the skills of the buttons */

/** elements of a damage, the one that gives its colour first: the order of the game, whatever their values */
const ELEMENTS: DamageKind[] = ['poison', 'cold', 'lightning', 'fire', 'magic']

/** `skillId` of Enchant, the skill of the Sorceress that adds fire to the weapon */
const ENCHANT = 52

/** whether Enchant is active, among the skills with a duration that a weapon set offers */
export const isEnchanted = (options: TimedSkillOption[]) =>
  options.some((skill) => skill.skillId === ENCHANT && skill.active)

/**
 * colour of a damage, as in the game: the one of its first element, none for a physical damage alone. The fire comes
 * first when Enchant is active (`enchanted`), for the damages that count it
 */
export const damageColor = (lines: Pick<DamageLine, 'kind'>[], enchanted = false) => {
  const order: DamageKind[] = enchanted ? ['fire', ...ELEMENTS] : ELEMENTS
  const element = order.find((kind) => lines.some((d) => d.kind === kind))
  return element ? ['damage', element] : []
}

/** damage of every type added up, the poison for its total over its duration: its text, its classes and its detail */
export const damageValue = (lines: DamageLine[], enchanted?: boolean) => {
  const total = lines.reduce((sum, d) => ({ min: sum.min + d.min, max: sum.max + d.max }), { min: 0, max: 0 })
  return {
    text: formatRange(total.min, total.max),
    tone: damageColor(lines, enchanted),
    detail: { damage: lines, total, enhanced: 'damage' as const },
  }
}

/** duration of a poison, in seconds: whole ones, or tenths under one second */
const poisonSeconds = ({ seconds, tenths }: DamageLine & { kind: 'poison' }) =>
  tenths === undefined ? seconds : tenths / 10

/** name of a damage type, in the language of the items, with the duration of the poison */
export const damageName = (d: DamageLine) =>
  d.kind === 'poison'
    ? tItem('stats.damage.poisonLength', { seconds: formatNumber(poisonSeconds(d)) })
    : tItem(`stats.damage.${d.kind}`)
