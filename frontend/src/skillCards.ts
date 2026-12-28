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
  /** values of the skill, and the choices that act on them */
  button: Pick<SkillButton, 'shapes' | 'shape' | 'holyShield' | 'values'>
  /** what the number in parentheses after the level is */
  baseHint: string
  /** skills that can take its place, itself included; none for a skill that cannot be changed */
  groups?: SkillGroup[]
  /** sentence under its values */
  note?: string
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
      note: skill.aura ? t('selectedSkills.activeAura') : undefined,
    }
  })

/**
 * cards of a mercenary: its attack skill, with the weapon set `set` of the character, then its aura, which nothing
 * replaces
 */
export function mercenarySkillCards(
  { usable, attack, aura }: MercenarySkills,
  set: number,
): SkillCard<'attack' | 'aura'>[] {
  const card = <K extends string>(key: K, side: string, skillId: number, values: SkillValues) => ({
    key,
    side,
    skill: usable.find((s) => s.id === skillId)!,
    button: { shapes: [], shape: null, holyShield: null, values },
    baseHint: t('selectedSkills.withoutItems'),
  })
  const attacks = usable.filter((s) => !s.aura)
  return [
    {
      ...card('attack', t('selectedSkills.attack'), attack.skillId, attack.values[set]!),
      groups: [{ name: null, skills: attacks }],
    },
    ...(aura
      ? [
          {
            ...card('aura', t('selectedSkills.auraCard'), aura.skillId, aura.values),
            note: t('selectedSkills.alwaysActive'),
          },
        ]
      : []),
  ]
}
