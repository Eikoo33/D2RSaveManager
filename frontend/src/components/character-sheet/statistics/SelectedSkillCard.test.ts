/** @module-tag component */
import { enableAutoUnmount, mount } from '@vue/test-utils'
import { afterEach, beforeEach, describe, expect, it } from 'vitest'
import type { DamageLine, SkillButton, SkillValues, Status, UsableSkill } from '../../../api'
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
} from '../../../selectedSkills.fixture'
import { store } from '../../../store'
import SelectedSkillCard from './SelectedSkillCard.vue'

const GROUPS = [{ name: null, skills: [ATTACK, SMITE, MIGHT] }]
const card = (skill: UsableSkill, over: Partial<SkillButton> = {}, note?: string) =>
  mount(SelectedSkillCard, {
    props: {
      side: 'Left',
      skill,
      button: skillButton(skill.id, over),
      baseHint: 'Points invested',
      groups: GROUPS,
      note,
    },
    attachTo: document.body,
  })
type W = ReturnType<typeof card>
const withValues = (over: Partial<SkillValues>, note?: string) => card(SMITE, { values: skillValues(over) }, note)
const text = (s: string) => s.replace(/\s+/g, ' ').trim()
const rows = (w: W) => w.findAll('.values tr').map((tr) => tr.findAll('th, td').map((c) => text(c.text())))
const value = (w: W, i = 0) => w.findAll('.values > tbody > tr > td')[i]!
const opener = (w: W) => w.get<HTMLButtonElement>('.trigger')
const notes = (w: W) => w.findAll('.note').map((p) => p.text())

enableAutoUnmount(afterEach)
beforeEach(() => {
  store.status = { language: 'en', itemLanguage: 'en' } as Status
})

describe('head of the card', () => {
  it('gives the side, the name, the level and the level without the items', () => {
    const w = card(SMITE)
    expect(w.get('.side').text()).toBe('Left')
    expect(w.get('.name').text()).toBe('Smite')
    expect(text(w.get('.levels').text())).toBe('lvl 6 (1)')
    expect(w.get('.levels .points').attributes('title')).toBe('Points invested')
    expect(w.get('.levels .level').classes('raised')).toBe(true)
  })

  it('leaves in the colour of the text a level that the items do not raise', () => {
    const w = card(MIGHT)
    expect(w.get('.levels .level').classes('raised')).toBe(false)
  })

  it('gives the level that the values count, raised by Battle Command, and not the one of the menu', () => {
    const w = card(MIGHT, { level: 13 })
    expect(text(w.get('.levels').text())).toBe('lvl 13 (12)')
    expect(w.get('.levels .level').classes('raised')).toBe(true)
  })

  it('has no number after the level of a skill without points, given by an item', () => {
    const { baseHint, ...props } = card(usableSkill(118, 'Holy Shock', { base: 0 }), { level: 15 }).props()
    expect(baseHint).toBe('Points invested')
    const w = mount(SelectedSkillCard, { props })
    expect(text(w.get('.levels').text())).toBe('lvl 15')
    expect(w.get('.levels .level').classes('raised')).toBe(true)
  })

  it('has no level for Attack', () => {
    expect(card(ATTACK).find('.levels').exists()).toBe(false)
  })
})

describe('values of the skill', () => {
  it('shows the attack rating and the total damage of a hit, without the name of a single weapon', () => {
    const damage = [damageLine('physical', 10, 20), damageLine('fire', 5, 6)]
    const w = withValues({ kind: 'hits', hits: [skillHit({ damage })] })
    expect(rows(w)).toEqual([
      ['Attack rating', '1,500'],
      ['Damage', '15–26'],
    ])
    expect(value(w).classes('raised')).toBe(true)
    expect(value(w, 1).classes()).toEqual(expect.arrayContaining(['damage', 'fire']))
  })

  it('leaves in the colour of the text an attack rating that nothing raises', () => {
    const attackRating = { value: 500, sources: skillHit().attackRating!.sources }
    expect(value(withValues({ kind: 'hits', hits: [skillHit({ attackRating })] })).classes('raised')).toBe(false)
  })

  it('names each of two weapons, even of the same name; a click on one asks for its card', async () => {
    const hits = [skillHit(), skillHit({ itemId: 'other', attackRating: null })]
    const w = withValues({ kind: 'hits', hits })
    expect(rows(w)).toEqual([
      ['Grief'],
      ['Attack rating', '1,500'],
      ['Damage', '10–20'],
      ['Grief'],
      ['Damage', '10–20'],
    ])
    await w.findAll('.weapon button')[1]!.trigger('click')
    expect(w.emitted('pick')).toEqual([['other']])
  })

  it('shows the attack rating alone when the damage is not known', () => {
    expect(rows(withValues({ kind: 'hits', hits: [skillHit({ damage: null })] }))).toEqual([['Attack rating', '1,500']])
  })

  it('leaves out a damage without any line', () => {
    expect(rows(withValues({ kind: 'hits', hits: [skillHit({ damage: [] })] }))).toEqual([['Attack rating', '1,500']])
  })

  it('has the part converted and the damage of the skill itself on their own lines', () => {
    const w = withValues({
      kind: 'hits',
      hits: [skillHit({ attackRating: null })],
      converted: { kind: 'magic', percent: 50 },
      ownDamage: damageLine('lightning', 1, 90),
    })
    expect(rows(w)).toEqual([
      ['Damage', '10–20'],
      ['Physical damage → Magic damage', '50%'],
      ['Damage of the skill itself', '1–90'],
    ])
    expect(value(w, 1).classes()).toEqual(expect.arrayContaining(['damage', 'magic']))
    expect(value(w, 1).find('button').exists()).toBe(false)
    expect(value(w, 2).classes()).toEqual(expect.arrayContaining(['damage', 'lightning']))
  })

  it('shows in green the poison of a javelin apart from its hit, with its duration in the detail', async () => {
    const ownDamage = poisonLine(711, 740)
    const hit = skillHit({ damage: [damageLine('physical', 41, 193)] })
    const w = withValues({ kind: 'hits', hits: [hit], ownDamage })
    expect(rows(w)).toEqual([
      ['Attack rating', '1,500'],
      ['Damage', '41–193'],
      ['Damage of the skill itself', '711–740'],
    ])
    expect(value(w, 2).classes()).toEqual(expect.arrayContaining(['damage', 'poison']))
    await value(w, 2).get('button').trigger('click')
    const detail = value(w, 2).findAll('.sources tr').map((tr) => tr.findAll('th, td').map((c) => text(c.text())))
    expect(detail).toEqual([
      ['', 'Min', 'Max'],
      ['Poison damage (3 s)', '711', '740'],
      ['Total', '711', '740'],
    ])
  })

  it('has one line per type for a spell, each in its colour', () => {
    const w = withValues({ kind: 'spell', damage: [damageLine('magic', 30, 30), poisonLine(5, 9)] })
    expect(rows(w)).toEqual([
      ['Magic damage', '30'],
      ['Poison damage (3 s)', '5–9'],
    ])
    expect(value(w).classes()).toEqual(expect.arrayContaining(['damage', 'magic']))
  })

  it('tells the damage per second from the one dealt at once', () => {
    const w = withValues({
      kind: 'damagePerSecond',
      perSecond: damageLine('fire', 100, 120),
      damage: [damageLine('fire', 7, 8), poisonLine(5, 9)],
    })
    expect(rows(w)).toEqual([
      ['Fire damage per second', '100–120'],
      ['Fire damage at once', '7–8'],
      ['Poison damage at once', '5–9'],
    ])
  })

  describe('with Enchant active, as in the game', () => {
    const colors = (over: Partial<SkillValues>) => {
      const w = mount(SelectedSkillCard, {
        props: { side: 'Left', skill: SMITE, button: skillButton(97, { values: skillValues(over) }), enchanted: true },
      })
      return w.findAll('.values tr:not(.weapon)').map((tr) => [tr.get('th').text(), tr.get('td').classes().at(-1)])
    }
    const DAMAGE = [damageLine('physical', 10, 20), damageLine('fire', 5, 6), poisonLine(5, 9)]

    it('shows in red the damage of each weapon that hits, whatever the other elements', () => {
      const hits = ['grief', 'other'].map((itemId) => skillHit({ itemId, attackRating: null, damage: DAMAGE }))
      expect(colors({ kind: 'hits', hits })).toEqual([
        ['Damage', 'fire'],
        ['Damage', 'fire'],
      ])
    })

    it('keeps the colour of a spell and of the damage of the skill itself', () => {
      const over = { ownDamage: damageLine('lightning', 1, 40), damage: [poisonLine(5, 9)] }
      expect(colors({ kind: 'spell', ...over })).toEqual([
        ['Damage of the skill itself', 'lightning'],
        ['Poison damage (3 s)', 'poison'],
      ])
    })
  })

  describe('damage of a skill that takes the colour of the normal attack', () => {
    const PHYSICAL = damageLine('physical', 98, 146)
    const FIRE = damageLine('fire', 1, 2)
    const COLD = damageLine('cold', 18, 54)
    const damageOf = (id: number, attack: DamageLine[], damage = [PHYSICAL], enchanted = false) => {
      const values = skillValues({ kind: 'hits', hits: [skillHit({ attackRating: null, damage })] })
      const skill = usableSkill(id, 'Skill')
      const w = mount(SelectedSkillCard, {
        props: { side: 'Left', skill, button: skillButton(id, { values }), attack, enchanted },
      })
      return w.getComponent({ name: 'SourcedValue' })
    }

    it.each([
      ['Dragon Talon', 255],
      ['Dragon Flight', 275],
    ])('gives %s the first element of the attack; its value and its detail stay physical', (_, id) => {
      const damage = damageOf(id, [PHYSICAL, damageLine('lightning', 2, 23), COLD])
      expect(damage.classes()).toEqual(expect.arrayContaining(['damage', 'cold']))
      expect(damage.text()).toContain('98–146')
      expect(damage.props('damage')).toEqual([PHYSICAL])
    })

    it('leaves a kick without colour when the attack is physical only', () => {
      expect(damageOf(255, [PHYSICAL]).classes()).not.toContain('damage')
    })

    it('gives a kick the red of an attack that counts an active Enchant', () => {
      expect(damageOf(255, [PHYSICAL, FIRE, COLD], [PHYSICAL], true).classes()).toContain('fire')
    })

    it.each([
      ['Dragon Tail', 270],
      ['Smite', 97],
    ])('leaves %s in the colour of its own damage', (_, id) => {
      expect(damageOf(id, [PHYSICAL, COLD], [PHYSICAL, FIRE]).classes()).toContain('fire')
      expect(damageOf(id, [PHYSICAL, COLD]).classes()).not.toContain('damage')
    })

    describe('with Vengeance, which adds fire, cold and lightning', () => {
      const LIGHTNING = damageLine('lightning', 2, 8)
      const OWN = [PHYSICAL, FIRE, COLD, LIGHTNING]

      it('gives it the element of the attack; its value and its detail stay its own', () => {
        const damage = damageOf(111, [PHYSICAL, LIGHTNING], OWN)
        expect(damage.classes()).toEqual(expect.arrayContaining(['damage', 'lightning']))
        expect(damage.text()).toContain('119–210')
        expect(damage.props('damage')).toEqual(OWN)
      })

      it('leaves it in the colour of its own elements when the attack is physical only', () => {
        expect(damageOf(111, [PHYSICAL], OWN).classes()).toContain('cold')
      })

      it('is red with an active Enchant', () => {
        expect(damageOf(111, [PHYSICAL, FIRE, LIGHTNING], OWN, true).classes()).toContain('fire')
      })
    })
  })

  it('pins the detail of a value, whose items open their card', async () => {
    const sources = [{ kind: 'item' as const, name: 'Raven Frost', pieces: null, itemId: 'ring', value: 1500 }]
    const w = withValues({ kind: 'hits', hits: [skillHit({ attackRating: { value: 1500, sources } })] })
    await value(w).get('button').trigger('focusin')
    await value(w).get('.sources button').trigger('click')
    expect(w.emitted('pick')).toEqual([['ring']])
    await value(w, 1).trigger('mouseenter')
    expect(value(w, 1).get('.sources').text()).toContain('Physical damage')
  })

  it('names its rows in the language of the items, its sentences in the one of the interface', () => {
    store.status = { language: 'en', itemLanguage: 'fr' } as Status
    expect(rows(withValues({ kind: 'hits', hits: [skillHit()] })).map((r) => r[0])).toEqual([
      "Taux d'attaque",
      'Dégâts',
    ])
    expect(notes(withValues({}))).toEqual(['No damage to show for this skill.'])
    expect(text(withValues({}).get('.levels').text())).toBe('lvl 6 (1)')
  })
})

describe('sentence in place of the values', () => {
  it('says that another weapon is needed', () => {
    expect(notes(withValues({ kind: 'otherWeapon' }))).toEqual(['This skill needs another weapon or a shield.'])
  })

  it('says that there is no damage to show, for no damage as for a calculation that is not known', () => {
    expect(notes(withValues({ kind: 'none' }))).toEqual(['No damage to show for this skill.'])
    expect(notes(withValues({ kind: 'spell', damage: [damageLine('fire', 1, 2)] }))).toEqual([])
  })

  it('is replaced by the note of the caller, which also follows the values of a skill that has some', () => {
    expect(notes(withValues({ kind: 'none' }, 'Always active.'))).toEqual(['Always active.'])
    const w = withValues({ kind: 'spell', damage: [damageLine('fire', 1, 2)] }, 'Always active.')
    expect(rows(w)).toHaveLength(1)
    expect(notes(w)).toEqual(['Always active.'])
  })
})

describe('active skill that acts on the values', () => {
  it('is told above the values, without a box nor a button, beside the sentence of a skill without any', () => {
    const w = mount(SelectedSkillCard, {
      props: { ...card(SMITE, { holyShield: true }).props(), counted: 'With Holy Shield.' },
    })
    expect(notes(w)).toEqual(['With Holy Shield.', 'No damage to show for this skill.'])
    expect(w.find('input').exists()).toBe(false)
    expect(w.findAll('button')).toHaveLength(1)
  })

  it('has no sentence when no active skill acts on it', () => {
    expect(notes(withValues({ kind: 'spell', damage: [damageLine('fire', 1, 2)] }))).toEqual([])
  })
})

describe('menu of the card', () => {
  const menu = (w: W) => w.findComponent({ name: 'SkillMenu' })

  it('opens and closes with a click on the head', async () => {
    const w = card(SMITE)
    expect(menu(w).exists()).toBe(false)
    expect(opener(w).attributes()).toMatchObject({ 'aria-haspopup': 'menu', 'aria-expanded': 'false' })
    await opener(w).trigger('click')
    expect(menu(w).props()).toMatchObject({
      label: 'Left',
      selectedId: 97,
      groups: GROUPS,
    })
    expect(opener(w).attributes('aria-expanded')).toBe('true')
    await opener(w).trigger('click')
    expect(menu(w).exists()).toBe(false)
  })

  it('has none without skills to choose from: the head is then not a button', () => {
    const { groups, ...props } = card(MIGHT).props()
    const w = mount(SelectedSkillCard, { props })
    expect(groups).toEqual(GROUPS)
    expect(w.get('.name').text()).toBe('Might')
    expect(w.find('button').exists()).toBe(false)
    expect(w.find('.chevron').exists()).toBe(false)
  })

  it('closes on the skill chosen and gives the focus back to the head', async () => {
    const w = card(SMITE)
    opener(w).element.focus()
    await opener(w).trigger('click')
    await w.get('[aria-label^="Might"]').trigger('click')
    expect(w.emitted('choose')).toEqual([[98]])
    expect(menu(w).exists()).toBe(false)
    expect(document.activeElement).toBe(opener(w).element)
  })

  it('closes with Escape and with a press elsewhere, without a choice', async () => {
    const w = card(SMITE)
    opener(w).element.focus()
    await opener(w).trigger('click')
    await w.get('[aria-label^="Smite"]').trigger('keydown', { key: 'Escape' })
    expect(menu(w).exists()).toBe(false)
    expect(document.activeElement).toBe(opener(w).element)
    await opener(w).trigger('click')
    document.body.dispatchEvent(new MouseEvent('mousedown', { bubbles: true }))
    await w.vm.$nextTick()
    expect(menu(w).exists()).toBe(false)
    expect(w.emitted('choose')).toBeUndefined()
  })

  it('shows a skill without image nor pictogram by its name', () => {
    expect(card(usableSkill(9999, 'New skill')).get('.trigger .picture').text()).toBe('New skill')
  })
})
