/** @module-tag component */
import { enableAutoUnmount, mount } from '@vue/test-utils'
import { afterEach, beforeEach, describe, expect, it } from 'vitest'
import type {
  CharacterStats,
  SkillButton,
  SkillValues,
  StatsWithSkills,
  StatValues,
  Status,
  UsableSkill,
} from '../../api'
import {
  ATTACK,
  damageLine,
  MIGHT,
  poisonLine,
  skillButton,
  skillHit,
  skillValues,
  SMITE,
  usableSkill,
} from '../../selectedSkills.fixture'
import { characterSkillCards } from '../../skillCards'
import { characterStats, detailedValue, statsWithSkills, statValues } from '../../statValues.fixture'
import { store } from '../../store'
import { ENCHANT } from '../../timedSkills.fixture'
import OverviewSummary from './OverviewSummary.vue'
import SelectedSkillCard from './statistics/SelectedSkillCard.vue'

const STRAFE = usableSkill(26, 'Strafe', { base: 20, level: 27 })
const TALON = usableSkill(255, 'Dragon Talon', { base: 20, level: 30 })
const buttons = (left: SkillButton, right: SkillButton) => ({
  usable: [ATTACK, SMITE, MIGHT, STRAFE, TALON] as UsableSkill[],
  left,
  right,
  auras: [],
})
const ATTACKS = buttons(skillButton(0), skillButton(0))

const summary = (over: Partial<CharacterStats> = {}, weaponSet = 0) => {
  const stats = { ...characterStats(), skillButtons: [ATTACKS, ATTACKS], ...over }
  const cards = characterSkillCards(stats.skillButtons[weaponSet]!, weaponSet, [])
  return mount(OverviewSummary, { props: { stats, weaponSet, cards } })
}
type W = ReturnType<typeof summary>
const text = (s: string) => s.replace(/\s+/g, ' ').trim()
const part = (w: W, title: string) => w.findAll('.part').find((p) => p.get('h4').text() === title)!
const rows = (w: W, title: string) =>
  part(w, title)
    .findAll('dl > div')
    .map((r) => [text(r.get('dt').text()), text(r.get('dd').text())])
/** classes of the values of a part, the colours of a damage in one word */
const tones = (w: W, title: string) =>
  part(w, title)
    .findAll('dd')
    .map((d) => d.classes().join(' '))
/** values with the items only, then those that the skills change, for the first weapon set */
const withStats = (equipped: Partial<StatValues>, skills: Partial<StatsWithSkills> | null = null) =>
  summary({
    equipped: [statValues(equipped), statValues()],
    withSkills: [skills && statsWithSkills(skills), null],
  })
/** summary whose left button holds `skill` with these values */
const leftSkill = (
  skill: UsableSkill,
  values: Partial<SkillValues>,
  over: Partial<CharacterStats> = {},
  level = skill.level,
) =>
  summary({
    skillButtons: [buttons(skillButton(skill.id, { level, values: skillValues(values) }), skillButton(0)), null],
    ...over,
  })

enableAutoUnmount(afterEach)
beforeEach(() => {
  store.status = { language: 'en', itemLanguage: 'en' } as Status
})

it('is a named block with five titled parts, in the order of the mockup, and nothing to click', () => {
  const w = summary()
  expect(w.classes()).toContain('panel')
  expect(w.attributes('aria-label')).toBe('Key values')
  expect(w.findAll('h4').map((h) => h.text())).toEqual([
    'Survival',
    'Hell res.',
    'Left button',
    'Right button',
    'Speed and luck',
  ])
  expect(w.find('button, a, [tabindex]').exists()).toBe(false)
})

describe('survival', () => {
  it('shows the life, the mana and the defense with the items, in the colours of the Character tab', () => {
    const w = summary({
      base: statValues({ life: 700, mana: 10 }),
      equipped: [statValues({ life: 1229, mana: 5 }), statValues()],
      defense: [detailedValue(50), detailedValue()],
    })
    expect(rows(w, 'Survival')).toEqual([
      ['Life', '1,229'],
      ['Mana', '5'],
      ['Defense', '50'],
    ])
    expect(tones(w, 'Survival')).toEqual(['raised', 'lowered', ''])
  })

  it('takes the values with the skills when they change them, coloured against those with the items', () => {
    const value = (n: number) => ({ value: n, sources: [] })
    const w = withStats({ life: 100, mana: 90 }, { life: value(150), mana: value(80), defense: value(2132) })
    expect(rows(w, 'Survival').map((r) => r[1])).toEqual(['150', '80', '2,132'])
    expect(tones(w, 'Survival')).toEqual(['raised', 'lowered', 'raised'])
  })
})

describe('resistances in Hell', () => {
  it('shows a negative one in red and one at its maximum in gold', () => {
    const w = withStats({
      resistances: { fire: [75, 58, 18], cold: [47, 27, -13], lightning: [75, 75, 75], poison: [63, 43, 0] },
    })
    expect(rows(w, 'Hell res.')).toEqual([
      ['Fire', '18%'],
      ['Cold', '-13%'],
      ['Lightning', '75%'],
      ['Poison', '0%'],
    ])
    expect(tones(w, 'Hell res.')).toEqual(['', 'lowered', 'capped', ''])
  })

  it('takes the value and the maximum with the skills', () => {
    const three = (n: number) => [n, n, n].map((value) => ({ value, sources: [] }))
    const none = { fire: null, cold: null, lightning: null, poison: null }
    const w = withStats(
      { resistances: { fire: [75, 75, 75], cold: [0, 0, 0], lightning: [75, 75, 75], poison: [0, 0, 0] } },
      {
        resistances: { ...none, fire: three(80), cold: three(30) },
        maxResistances: { ...none, fire: { value: 80, sources: [] }, lightning: { value: 80, sources: [] } },
      },
    )
    expect(rows(w, 'Hell res.').map((r) => r[1])).toEqual(['80%', '30%', '75%', '0%'])
    expect(tones(w, 'Hell res.')).toEqual(['capped', '', '', ''])
  })
})

describe('speeds and luck', () => {
  it('shows the four bonuses of the items with their sign, a bonus of nothing included', () => {
    const w = withStats({ attackSpeed: 70, castRate: 0, runWalk: -5, magicFind: 1194 })
    expect(rows(w, 'Speed and luck')).toEqual([
      ['Attack', '+70%'],
      ['Cast', '+0%'],
      ['Run / walk', '-5%'],
      ['Magic items', '+1,194%'],
    ])
  })
})

describe('skills of the buttons', () => {
  const skill = (w: W, title = 'Left button') => text(part(w, title).get('.skill').text())
  const level = (w: W) => part(w, 'Left button').find('.level')

  it('gives the name and the level that the values count, blue when it is raised, for each button', () => {
    const w = summary({
      skillButtons: [buttons(skillButton(26, { level: 29 }), skillButton(98, { level: 12 })), null],
    })
    expect([skill(w), skill(w, 'Right button')]).toEqual(['Strafe lvl 29', 'Might lvl 12'])
    expect(w.findAll('.level').map((l) => l.classes('raised'))).toEqual([true, false])
  })

  it('has no level for Attack', () => {
    const w = summary()
    expect(skill(w)).toBe('Attack')
    expect(level(w).exists()).toBe(false)
  })

  it('shows the attack rating and the damage of a hit, added up, in the colours of its card', () => {
    const w = leftSkill(STRAFE, {
      kind: 'hits',
      hits: [skillHit({ damage: [damageLine('physical', 1000, 2000), damageLine('cold', 5, 6)] })],
    })
    expect(rows(w, 'Left button')).toEqual([
      ['Attack rating', '1,500'],
      ['Damage', '1,005–2,006'],
    ])
    expect(tones(w, 'Left button')).toEqual(['raised', 'damage cold'])
  })

  it('gives a kick the colour of the normal attack, and the hits the red of an active Enchant', () => {
    const attack = [damageLine('physical', 1, 2), damageLine('fire', 1, 1), damageLine('cold', 1, 1)]
    const kick = { kind: 'hits' as const, hits: [skillHit({ attackRating: null })] }
    expect(tones(leftSkill(TALON, kick, { damage: [attack, null] }), 'Left button')).toEqual(['damage cold'])
    const enchanted = { damage: [attack, null], timedSkills: [[{ ...ENCHANT, active: true }], []] }
    expect(tones(leftSkill(TALON, kick, enchanted), 'Left button')).toEqual(['damage fire'])
  })

  const other = { name: 'Phase Blade', itemId: 'phase-blade', damage: [damageLine('physical', 5, 7)] }

  it('has one attack rating for two weapons that share it, then the damage of each one under its name', () => {
    const w = leftSkill(STRAFE, { kind: 'hits', hits: [skillHit(), skillHit(other)] })
    expect(rows(w, 'Left button')).toEqual([
      ['Attack rating', '1,500'],
      ['Grief', '10–20'],
      ['Phase Blade', '5–7'],
    ])
  })

  it('has one attack rating per weapon when they differ', () => {
    const w = leftSkill(STRAFE, {
      kind: 'hits',
      hits: [skillHit(), skillHit({ ...other, attackRating: { value: 1400, sources: [] } })],
    })
    expect(rows(w, 'Left button')).toEqual([
      ['Attack rating (Grief)', '1,500'],
      ['Attack rating (Phase Blade)', '1,400'],
      ['Grief', '10–20'],
      ['Phase Blade', '5–7'],
    ])
  })

  it('leaves out the damage or the attack rating that is not known', () => {
    const values = (over: object) => ({ kind: 'hits' as const, hits: [skillHit(over)] })
    expect(rows(leftSkill(SMITE, values({ attackRating: null })), 'Left button')).toEqual([['Damage', '10–20']])
    expect(rows(leftSkill(SMITE, values({ damage: null })), 'Left button')).toEqual([['Attack rating', '1,500']])
  })

  it('leaves to the card of Berserk the part of its damage dealt as magic', () => {
    const berserk = usableSkill(152, 'Berserk')
    const values = {
      kind: 'hits' as const,
      hits: [skillHit(), skillHit(other)],
      converted: { kind: 'magic' as const, percent: 100 },
    }
    const usable = [ATTACK, berserk]
    const left = skillButton(152, { level: 25, values: skillValues(values) })
    expect(rows(summary({ skillButtons: [{ ...ATTACKS, usable, left }, null] }), 'Left button')).toEqual([
      ['Attack rating', '1,500'],
      ['Grief', '10–20'],
      ['Phase Blade', '5–7'],
    ])
    const card = mount(SelectedSkillCard, { props: { side: 'Left', skill: berserk, button: left } })
    expect(text(card.text())).toContain('Physical damage → Magic damage100%')
  })

  it('shows the damage of the skill itself after the one of the hit', () => {
    const w = leftSkill(STRAFE, {
      kind: 'hits',
      hits: [skillHit({ attackRating: null })],
      ownDamage: damageLine('lightning', 1, 90),
    })
    expect(rows(w, 'Left button')).toEqual([
      ['Damage', '10–20'],
      ['Damage of the skill itself', '1–90'],
    ])
    expect(tones(w, 'Left button')).toEqual(['', 'damage lightning'])
  })

  it('shows the damage of a spell in the colour of its element, without an attack rating', () => {
    const w = leftSkill(STRAFE, { kind: 'spell', damage: [damageLine('lightning', 4, 6314)] })
    expect(rows(w, 'Left button')).toEqual([['Damage', '4–6,314']])
    expect(tones(w, 'Left button')).toEqual(['damage lightning'])
  })

  it('names each type of a spell that has several, as its card', () => {
    const w = leftSkill(STRAFE, { kind: 'spell', damage: [damageLine('magic', 30, 30), poisonLine(5, 9)] })
    expect(rows(w, 'Left button')).toEqual([
      ['Magic damage', '30'],
      ['Poison damage (3 s)', '5–9'],
    ])
  })

  it('tells the damage per second from the one dealt at once', () => {
    const w = leftSkill(STRAFE, {
      kind: 'damagePerSecond',
      perSecond: damageLine('fire', 100, 120),
      damage: [damageLine('fire', 7, 8)],
    })
    expect(rows(w, 'Left button')).toEqual([
      ['Fire damage per second', '100–120'],
      ['Fire damage at once', '7–8'],
    ])
  })

  it.each(['none', 'otherWeapon'] as const)(
    'shows only the name and the level of a skill without a value: %s',
    (kind) => {
      const w = leftSkill(SMITE, { kind })
      expect(text(part(w, 'Left button').text())).toBe('Left buttonSmite lvl 6')
      expect(part(w, 'Left button').find('dl').exists()).toBe(false)
    },
  )
})

it('shows the values of the weapon set II', () => {
  const second = buttons(skillButton(97, { values: skillValues({ kind: 'hits', hits: [skillHit()] }) }), skillButton(0))
  const w = summary(
    {
      equipped: [
        statValues(),
        statValues({ life: 900, attackSpeed: 20, resistances: { ...statValues().resistances, fire: [0, 0, 40] } }),
      ],
      defense: [detailedValue(5), detailedValue(5, 700)],
      withSkills: [statsWithSkills({ life: { value: 1, sources: [] } }), null],
      skillButtons: [ATTACKS, second],
    },
    1,
  )
  expect(rows(w, 'Survival').map((r) => r[1])).toEqual(['900', '10', '700'])
  expect(rows(w, 'Hell res.')[0]).toEqual(['Fire', '40%'])
  expect(rows(w, 'Left button')).toHaveLength(2)
  expect(rows(w, 'Speed and luck')[0]).toEqual(['Attack', '+20%'])
})

it('writes its titles in the language of the interface, its rows in the one of the items', () => {
  store.status = { language: 'fr', itemLanguage: 'en' } as Status
  const w = summary()
  expect(w.attributes('aria-label')).toBe('Valeurs clés')
  expect(w.findAll('h4').map((h) => h.text())).toEqual([
    'Survie',
    'Rés. Enfer',
    'Bouton gauche',
    'Bouton droit',
    'Vitesses et chance',
  ])
  expect(rows(w, 'Survie').map((r) => r[0])).toEqual(['Life', 'Mana', 'Defense'])
  store.status = { language: 'en', itemLanguage: 'fr' } as Status
  expect(rows(summary(), 'Speed and luck').map((r) => r[0])).toEqual([
    'Attaque',
    'Incantation',
    'Marche / course',
    'Objets magiques',
  ])
})
