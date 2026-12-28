import type { SkillButton, SkillButtons, UsableSkill } from './api'
import { t } from './i18n'
import type { SkillButtonKey } from './skillChoice'

/** Cards of the Skills block (`SelectedSkills`), made from the skills that a wearer has selected */

export interface SkillCard<K extends string> {
  /** what the card stands for, given back with the skill chosen on it */
  key: K
  /** its name on the card, in the language of the interface */
  side: string
  skill: UsableSkill
  button: SkillButton
  /** skills that can take its place, itself included */
  options: UsableSkill[]
  /** sentence under its values */
  note?: string
}

/** cards of the left and of the right button of a character, with the weapon set `set` (0 = I, 1 = II) */
export const characterSkillCards = (buttons: SkillButtons, set: number): SkillCard<SkillButtonKey>[] =>
  (['left', 'right'] as const).map((side) => {
    const button = buttons[side]
    const skill = buttons.usable.find((s) => s.id === button.skillId)!
    return {
      key: `${side}Skill${set === 0 ? 1 : 2}`,
      side: t(`selectedSkills.${side}`),
      skill,
      button,
      options: buttons.usable.filter((s) => s.buttons[side]),
      // only the right button accepts an aura: it is then the active aura of the character
      note: skill.aura ? t('selectedSkills.activeAura') : undefined,
    }
  })
