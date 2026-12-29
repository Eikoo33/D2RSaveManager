import type { MercenarySkills, SkillButton, SkillButtons, SkillValues, UsableSkill } from './api'
import { formatNumber, t, tCount, tItem } from './i18n'
import type { SkillButtonKey } from './skillChoice'

/** Cards of the Skills block (`SelectedSkills`), made from the skills of a character or of its mercenary */

/** skill on a card or in its menu; `level`: null for Attack and the throws */
export type CardSkill = Pick<UsableSkill, 'id' | 'name' | 'icon' | 'base' | 'level' | 'aura'>

/** skills that stand together in the menu, under a name or alone */
export interface SkillGroup {
  name: string | null
  skills: CardSkill[]
}

export interface SkillCard<K extends string> {
  /** what the card stands for, given back with the skill chosen on it */
  key: K
  /** its name on the card, in the language of the interface */
  side: string
  skill: CardSkill
  /** values of the skill, and the level that they count: Battle Command raises it, unlike the one of `skill` */
  button: Pick<SkillButton, 'level' | 'values'>
  /** what the number in parentheses after the level is; no number without it */
  baseHint?: string
  /** skills that can take its place, itself included; none for a skill that cannot be changed */
  groups?: SkillGroup[]
  /** sentence under its values */
  note?: string
  /** sentence above its values: what they count of the active skills */
  counted?: string
}

/** Attack and the throws, then each tree of the class, then the skills that only the items give */
const treeGroups = (skills: UsableSkill[], trees: string[]): SkillGroup[] =>
  [
    { name: null, skills: skills.filter((s) => s.level === null) },
    ...trees.map((name, i) => ({
      name,
      skills: skills
        .flatMap((s) => (s.cell?.tree === i + 1 ? [{ ...s, cell: s.cell }] : []))
        .sort((a, b) => a.cell.row - b.cell.row || a.cell.column - b.cell.column),
    })),
    { name: tItem('skills.fromItems'), skills: skills.filter((s) => s.level !== null && !s.cell) },
  ].filter((group) => group.skills.length)

/**
 * what the values of a skill count of the active skills: Holy Shield for Smite, the shape for a skill possible in both
 * (Fire Claws); nothing for the others
 */
const counted = ({ holyShield, shapes, shape }: SkillButton): string | undefined => {
  const block = t('timedSkills.title')
  if (holyShield !== null) {
    const skill = tItem('selectedSkills.holyShield')
    return t(holyShield ? 'selectedSkills.withSkill' : 'selectedSkills.withoutSkill', { skill, block })
  }
  return shapes.length > 1
    ? t('selectedSkills.inShape', { skill: tItem(`selectedSkills.shape.${shape!}`), block })
    : undefined
}

/**
 * cards of the left and of the right button of a character, with the weapon set `set` (0 = I, 1 = II); `trees`: names
 * of the trees of its class, in their order
 */
export const characterSkillCards = (
  buttons: SkillButtons,
  set: number,
  trees: string[],
): (SkillCard<SkillButtonKey> & { button: SkillButton })[] =>
  (['left', 'right'] as const).map((side) => {
    const button = buttons[side]
    const skill = buttons.usable.find((s) => s.id === button.skillId)!
    return {
      key: `${side}Skill${set === 0 ? 1 : 2}`,
      side: t(`selectedSkills.${side}`),
      skill,
      button,
      baseHint: tCount('selectedSkills.points', skill.base, { n: formatNumber(skill.base) }),
      groups: treeGroups(
        buttons.usable.filter((s) => s.buttons[side]),
        trees,
      ),
      // only the right button accepts an aura: it is then the active aura of the character
      counted: counted(button),
      note: skill.aura ? t('selectedSkills.activeAura') : undefined,
    }
  })

/**
 * cards of the auras that the items of a character give and that deal a damage around it: nothing to choose there, the
 * user switches them off with the other auras (`AuraChoice`)
 */
export const damageAuraCards = ({ auras }: SkillButtons): SkillCard<`aura${number}`>[] =>
  auras.map(({ skillId, name, icon, level, values }) => ({
    key: `aura${skillId}`,
    side: t('selectedSkills.auraCard'),
    // no point is invested in it: its level comes from the items
    skill: { id: skillId, name, icon, base: 0, level, aura: true },
    button: { level, values },
    note: t('selectedSkills.around'),
  }))

/**
 * cards of a mercenary: its attack skill, with the weapon set `set` of the character, then its aura, which nothing
 * replaces
 */
export function mercenarySkillCards(
  { usable, attack, aura }: MercenarySkills,
  set: number,
): SkillCard<'attack' | 'aura'>[] {
  const card = <K extends string>(key: K, side: string, skillId: number, level: number, values: SkillValues) => ({
    key,
    side,
    skill: usable.find((s) => s.id === skillId)!,
    button: { level, values },
    baseHint: t('selectedSkills.withoutItems'),
  })
  const attacks = usable.filter((s) => !s.aura)
  return [
    {
      ...card('attack', t('selectedSkills.attack'), attack.skillId, attack.level, attack.values[set]!),
      groups: [{ name: null, skills: attacks }],
    },
    ...(aura
      ? [
          {
            ...card('aura', t('selectedSkills.auraCard'), aura.skillId, aura.level, aura.values),
            note: t('selectedSkills.alwaysActive'),
          },
        ]
      : []),
  ]
}
