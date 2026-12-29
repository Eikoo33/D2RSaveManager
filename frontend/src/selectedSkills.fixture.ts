import type {
  DamageAura,
  DamageKind,
  DamageLine,
  MercenarySkill,
  MercenarySkills,
  SkillButton,
  SkillHit,
  SkillValues,
  UsableSkill,
} from './api'

/** skill that a character can put on both buttons, of its class by default; `over` replaces the given fields */
export const usableSkill = (id: number, name: string, over: Partial<UsableSkill> = {}): UsableSkill => ({
  id,
  name,
  icon: name.toLowerCase().replace(/\s+/g, ''),
  element: null,
  base: 1,
  level: 1,
  cell: { tree: 1, row: 1, column: 1 },
  aura: false,
  buttons: { left: true, right: true },
  ...over,
})

export const ATTACK = usableSkill(0, 'Attack', { base: 0, level: null, cell: null })
export const SMITE = usableSkill(97, 'Smite', { base: 1, level: 6 })
export const MIGHT = usableSkill(98, 'Might', {
  base: 12,
  level: 12,
  cell: { tree: 2, row: 1, column: 1 },
  aura: true,
  buttons: { left: false, right: true },
})

/** damage of a type, its single source being the weapon */
export const damageLine = (kind: Exclude<DamageKind, 'poison'>, min: number, max: number): DamageLine => ({
  kind,
  min,
  max,
  seconds: null,
  sources: [{ kind: 'item', name: 'Grief', pieces: null, itemId: 'grief', min, max }],
})
/** damage of a poison, over 3 seconds */
export const poisonLine = (min: number, max: number): DamageLine => ({
  kind: 'poison',
  min,
  max,
  seconds: 3,
  sources: [],
})

export const skillHit = (over: Partial<SkillHit> = {}): SkillHit => ({
  name: 'Grief',
  itemId: 'grief',
  attackRating: {
    value: 1500,
    sources: [
      { kind: 'base', name: null, pieces: null, itemId: null, value: 500 },
      { kind: 'item', name: 'Ring', pieces: null, itemId: 'ring', value: 1000 },
    ],
  },
  damage: [damageLine('physical', 10, 20)],
  ...over,
})

/** values of a skill, none by default */
export const skillValues = (over: Partial<SkillValues> = {}): SkillValues => ({
  kind: 'none',
  hits: [],
  converted: null,
  ownDamage: null,
  damage: [],
  perSecond: null,
  ...over,
})

export const skillButton = (skillId: number, over: Partial<SkillButton> = {}): SkillButton => ({
  skillId,
  savedSkillId: skillId,
  level: [ATTACK, SMITE, MIGHT].find((skill) => skill.id === skillId)?.level ?? null,
  shapes: [],
  shape: null,
  holyShield: null,
  values: skillValues(),
  ...over,
})

/** aura of an item that deals a damage around the character */
export const HOLY_SHOCK: DamageAura = {
  skillId: 118,
  name: 'Holy Shock',
  icon: 'holyshock',
  level: 15,
  values: skillValues({ kind: 'spell', damage: [damageLine('lightning', 1, 450)] }),
}

export const mercenarySkill = (id: number, name: string, over: Partial<MercenarySkill> = {}): MercenarySkill => ({
  id,
  name,
  icon: name.toLowerCase().replace(/\s+/g, ''),
  element: null,
  base: 23,
  level: 23,
  aura: false,
  ...over,
})
export const JAB = mercenarySkill(10, 'Jab')
export const HOLY_FREEZE = mercenarySkill(114, 'Holy Freeze', { base: 16, level: 18, aura: true })

/** skills of a mercenary of act 2: Jab, a hit whose damage differs with the weapon set, and Holy Freeze */
export const mercenarySkills = (over: Partial<MercenarySkills> = {}): MercenarySkills => ({
  usable: [JAB, HOLY_FREEZE],
  attack: {
    skillId: 10,
    defaultSkillId: 10,
    level: 23,
    values: [10, 30].map((min) =>
      skillValues({ kind: 'hits', hits: [skillHit({ damage: [damageLine('physical', min, 50)] })] }),
    ),
  },
  aura: { skillId: 114, level: 18, values: skillValues({ kind: 'spell', damage: [damageLine('cold', 38, 41)] }) },
  ...over,
})
