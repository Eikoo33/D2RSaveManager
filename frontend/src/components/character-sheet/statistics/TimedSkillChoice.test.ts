/** @module-tag component */
import { mount } from '@vue/test-utils'
import { beforeEach, describe, expect, it } from 'vitest'
import type { GameMode, Status, TimedSkillOption } from '../../../api'
import { store } from '../../../store'
import { switchTimedSkill, timedSkillChoice } from '../../../timedSkillChoice'
import {
  BATTLE_ORDERS,
  CHILLING_ARMOR,
  CONCENTRATE,
  ENCHANT,
  FERAL_RAGE,
  FORTITUDE_ARMOR,
  FROZEN_ARMOR,
  MAUL,
  SHIVER_ARMOR,
  SHOUT,
  TREACHERY_FADE,
  TREACHERY_VENOM,
  WEREBEAR,
  WEREWOLF,
  bothSources,
  timedSkill,
} from '../../../timedSkills.fixture'
import TimedSkillChoice from './TimedSkillChoice.vue'

const MODE: GameMode = { gameKind: 'rotw', hardcore: false }
const BARBARIAN = [SHOUT, CONCENTRATE, BATTLE_ORDERS]
const SORCERESS = [FROZEN_ARMOR, SHIVER_ARMOR, ENCHANT, CHILLING_ARMOR]
const DRUID = [WEREWOLF, WEREBEAR, FERAL_RAGE, MAUL]

const block = (options: TimedSkillOption[], over: Record<string, unknown> = {}) =>
  mount(TimedSkillChoice, { props: { options, mode: MODE, characterId: '/Picsou', weaponSet: 0, ...over } })
type W = ReturnType<typeof block>
/** lines drawn: the text of each one after its box `[x]` or its radio button `(x)`, set in when it goes with another */
const lines = (w: W) =>
  w.findAll('label').map((label) => {
    const { checked, type } = label.get('input').element
    const mark = checked ? 'x' : ' '
    const control = type === 'radio' ? `(${mark})` : `[${mark}]`
    return `${label.classes('under') ? '  ' : ''}${control} ${label.text().replace(/\s+/g, ' ')}`
  })
/** the same without the levels */
const states = (w: W) => lines(w).map((line) => line.split(' ·')[0])
const tick = (w: W, name: string, on = true) =>
  w
    .findAll('label')
    .find((label) => label.text().startsWith(name))!
    .get('input')
    .setValue(on)
const chosen = () => timedSkillChoice(MODE, '/Picsou')
/** an option as the backend gives it back once chosen */
const asked = (option: TimedSkillOption, active: boolean) => ({ ...option, chosen: true, active })

beforeEach(() => {
  localStorage.clear()
  store.status = { language: 'en' } as Status
})

describe('choice of the active skills', () => {
  it('draws nothing without a skill to choose', () => {
    expect(block([]).find('*').exists()).toBe(false)
  })

  it('has a box per skill, none ticked at first, and tells the weapon set that gives the level when it is not shown', async () => {
    const w = block(BARBARIAN)
    expect(w.get('legend').text()).toBe('Active skills')
    expect(w.get('legend').attributes('title')).toBe(
      'The save does not tell which skills are active. Choose the ones to count.',
    )
    expect(lines(w)).toEqual([
      '[ ] Shout · lvl 13 (weapon set II)',
      '[ ] Concentrate · lvl 8 (weapon set II)',
      '[ ] Battle Orders · lvl 32 (weapon set II)',
    ])
    expect(w.findAll('input:disabled')).toHaveLength(0)
    await w.setProps({ weaponSet: 1 })
    expect(lines(w)[0]).toBe('[ ] Shout · lvl 13')
  })

  it('keeps the number of a level with its word, at the end of a line too', () => {
    expect(block([BATTLE_ORDERS]).get('label').text()).toContain('lvl\u00a032 (weapon set II)')
  })

  describe('skill at the level that an item gives', () => {
    it.each([
      ['struck', 20, '20% when struck', '20\u00a0% quand vous êtes touché'],
      ['attack', 20, '20% on attack', "20\u00a0% à l'attaque"],
      ['striking', 35, '35% on striking', '35\u00a0% en touchant'],
      ['kill', 30, '30% on kill', '30\u00a0% en tuant'],
      ['charges', null, 'charges', 'charges'],
    ] as const)('names the item, then what triggers it: %s', (trigger, chance, en, fr) => {
      const skill = { ...ENCHANT, item: { name: 'Demon Limb', trigger, chance } }
      const text = () => block([skill]).get('label').text()
      expect(text()).toBe(`Enchant · lvl\u00a07 · Demon Limb, ${en}`)
      store.status = { language: 'fr' } as Status
      expect(text()).toBe(`Enchant · niv.\u00a07 · Demon Limb, ${fr}`)
    })

    it('is a box or a radio button like the others, and names the weapon set before the item', () => {
      expect(lines(block([FORTITUDE_ARMOR]))).toEqual(['[ ] Chilling Armor · lvl 15 · Fortitude, 20% when struck'])
      const armour = { ...FORTITUDE_ARMOR, weaponSet: 2, excludes: ['40'] }
      expect(lines(block([{ ...FROZEN_ARMOR, excludes: ['60i'] }, armour])).slice(1)).toEqual([
        '( ) Frozen Armor · lvl 7',
        '( ) Chilling Armor · lvl 15 (weapon set II) · Fortitude, 20% when struck',
      ])
    })
  })

  describe('skill of the character that an item gives too', () => {
    const [own, item] = bothSources({ ...CHILLING_ARMOR, level: 8 }, FORTITUDE_ARMOR)
    const [enchant, limb] = bothSources(
      ENCHANT,
      timedSkill(52, 'Enchant', { id: '52i', level: 23, item: { name: 'Demon Limb', trigger: 'charges', chance: null } }),
    )

    it('has both lines in its group, of which one can be picked', async () => {
      const w = block([own!, item!])
      expect(w.get('fieldset fieldset legend').text()).toBe('Cold armors: only one at a time')
      expect(lines(w)).toEqual([
        '(x) None',
        '( ) Chilling Armor · lvl 8',
        '( ) Chilling Armor · lvl 15 · Fortitude, 20% when struck',
      ])
      await w.findAll('input')[2]!.setValue(true)
      expect(chosen()).toEqual(['60i'])
      await w.findAll('input')[1]!.setValue(true)
      expect(states(w)).toEqual(['( ) None', '(x) Chilling Armor', '( ) Chilling Armor'])
      expect(chosen()).toEqual(['60'])
    })

    it('makes a group named after the skill when the game has no group for it', () => {
      const w = () => block([enchant!, limb!, SHOUT])
      expect(w().get('fieldset fieldset legend').text()).toBe('Enchant: only one source at a time')
      expect(states(w())).toEqual(['[ ] Shout', '(x) None', '( ) Enchant', '( ) Enchant'])
      store.status = { language: 'fr' } as Status
      expect(w().get('fieldset fieldset legend').text()).toBe('Enchant\u00a0: une seule source à la fois')
    })

    it('shows the one that the backend counts when a choice holds several of a group: the first one of its list', () => {
      localStorage.setItem('d2r.timedSkills.rotw.softcore./Picsou', '["40i","60"]')
      const [frozen, cast] = bothSources(FROZEN_ARMOR, { ...FORTITUDE_ARMOR, id: '40i', skillId: 40, name: 'Frozen Armor' })
      const w = block([frozen!, { ...CHILLING_ARMOR, excludes: ['40', '40i'] }, cast!])
      expect(states(w)).toEqual(['( ) None', '( ) Frozen Armor', '( ) Frozen Armor', '(x) Chilling Armor'])
    })

    it('has both lines in the tab of the mercenary when it reaches the mercenary', () => {
      const orders = bothSources(SHOUT, { ...SHOUT, id: '138i', item: { name: 'Amulet', trigger: 'charges', chance: null } })
      expect(states(block(orders, { mercenary: true }))).toEqual(['(x) None', '( ) Shout', '( ) Shout'])
    })
  })

  it('remembers each tick for the character, and tells it to the parent', async () => {
    const w = block(BARBARIAN)
    await tick(w, 'Battle Orders')
    await tick(w, 'Shout')
    expect(lines(w).map((l) => l.slice(0, 7))).toEqual(['[x] Sho', '[ ] Con', '[x] Bat'])
    expect(chosen()).toEqual(['149', '138'])
    await tick(w, 'Battle Orders', false)
    expect(chosen()).toEqual(['138'])
    expect(w.emitted('change')).toHaveLength(3)
  })

  describe('skills that exclude each other', () => {
    it('are radio buttons after the boxes, in a group that says it, with none of them first', () => {
      const w = block(SORCERESS)
      expect(lines(w)).toEqual([
        '[ ] Enchant · lvl 7',
        '(x) None',
        '( ) Frozen Armor · lvl 7',
        '( ) Shiver Armor · lvl 7',
        '( ) Chilling Armor · lvl 7',
      ])
      const group = w.get('fieldset fieldset')
      expect(group.get('legend').text()).toBe('Cold armors: only one at a time')
      expect(group.findAll('input')).toHaveLength(4)
    })

    it.each([
      [1, 'Cold armors: only one at a time', 'Armures de froid\u00a0: une seule à la fois'],
      [2, 'Shadow disciplines: only one at a time', "Disciplines de l'ombre\u00a0: une seule à la fois"],
      [3, 'Shapes: only one at a time', 'Métamorphoses\u00a0: une seule à la fois'],
      [6, 'Hexes: only one at a time', 'Maléfices\u00a0: un seul à la fois'],
      [7, 'Only one at a time', 'Une seule à la fois'],
      [null, 'Only one at a time', 'Une seule à la fois'],
    ])('name their group %s of the game, or only say the rule without a known name', (group, en, fr) => {
      const heading = () =>
        block([FROZEN_ARMOR, SHIVER_ARMOR].map((o) => ({ ...o, group })))
          .get('fieldset fieldset legend')
          .text()
      expect(heading()).toBe(en)
      store.status = { language: 'fr' } as Status
      expect(heading()).toBe(fr)
    })

    it('agree their first choice with the name of the group', () => {
      store.status = { language: 'fr' } as Status
      const none = (group: number) =>
        states(block([FROZEN_ARMOR, SHIVER_ARMOR].map((o) => ({ ...o, group }))))[0]
      expect([1, 6].map(none)).toEqual(['(x) Aucune', '(x) Aucun'])
    })

    it('have their block without any box', () => {
      expect(states(block([FROZEN_ARMOR, SHIVER_ARMOR]))).toEqual(['(x) None', '( ) Frozen Armor', '( ) Shiver Armor'])
    })

    it('leave their place to the one picked, and to none of them, without a change of the boxes', async () => {
      const w = block(SORCERESS)
      await tick(w, 'Enchant')
      await tick(w, 'Shiver Armor')
      await tick(w, 'Chilling Armor')
      expect(states(w)).toEqual([
        '[x] Enchant',
        '( ) None',
        '( ) Frozen Armor',
        '( ) Shiver Armor',
        '(x) Chilling Armor',
      ])
      expect(w.get('.chosen').text()).toContain('Chilling Armor')
      expect(chosen()).toEqual(['52', '60'])
      await tick(w, 'None')
      expect(states(w).slice(0, 2)).toEqual(['[x] Enchant', '(x) None'])
      expect(w.find('.chosen').exists()).toBe(false)
      expect(chosen()).toEqual(['52'])
      expect(w.emitted('change')).toHaveLength(4)
    })

    it('have radio buttons of their own, whatever the other groups and blocks of the page', () => {
      const speed = timedSkill(258, 'Burst of Speed', { excludes: ['267'] })
      const fade = timedSkill(267, 'Fade', { excludes: ['258'] })
      const page = mount({
        components: { TimedSkillChoice },
        setup: () => ({ props: { options: [...SORCERESS, speed, fade], mode: MODE, characterId: '/P', weaponSet: 0 } }),
        template: '<div><TimedSkillChoice v-bind="props" /><TimedSkillChoice v-bind="props" /></div>',
      })
      const names = page
        .findAll('fieldset fieldset')
        .map((group) => new Set(group.findAll<HTMLInputElement>('input').map((input) => input.element.name)))
      expect(names.map((of) => of.size)).toEqual([1, 1, 1, 1])
      expect(new Set(names.flatMap((of) => [...of])).size).toBe(4)
    })

    it('keep a box when a single one is offered', () => {
      expect(states(block([FROZEN_ARMOR, ENCHANT]))).toEqual(['[ ] Frozen Armor', '[ ] Enchant'])
    })

    it('show the first one of an older choice that holds two of them, and none takes them all away', async () => {
      localStorage.setItem('d2r.timedSkills.rotw.softcore./Picsou', '[60,52,50]')
      const w = block(SORCERESS)
      expect(states(w)).toEqual([
        '[x] Enchant',
        '( ) None',
        '( ) Frozen Armor',
        '(x) Shiver Armor',
        '( ) Chilling Armor',
      ])
      await tick(w, 'None')
      expect(chosen()).toEqual(['52'])
    })
  })

  describe('skill that asks for a shape', () => {
    it('is a box under its shape, and picks this shape when it is ticked', async () => {
      const w = block(DRUID)
      expect(states(w)).toEqual(['(x) None', '( ) Werewolf', '  [ ] Feral Rage', '( ) Werebear', '  [ ] Maul'])
      await tick(w, 'Feral Rage')
      expect(states(w)).toEqual(['( ) None', '(x) Werewolf', '  [x] Feral Rage', '( ) Werebear', '  [ ] Maul'])
      await tick(w, 'Maul')
      expect(states(w)).toEqual(['( ) None', '( ) Werewolf', '  [ ] Feral Rage', '(x) Werebear', '  [x] Maul'])
      expect(w.emitted('change')).toHaveLength(2)
    })

    it('is unticked when its shape is left, for another one or for none', async () => {
      const w = block(DRUID)
      await tick(w, 'Feral Rage')
      await tick(w, 'Werebear')
      expect(chosen()).toEqual(['228'])
      await tick(w, 'Maul')
      await tick(w, 'None')
      expect(chosen()).toEqual([])
    })

    it('leaves its shape when it is unticked', async () => {
      const w = block(DRUID)
      await tick(w, 'Feral Rage')
      await tick(w, 'Feral Rage', false)
      expect(states(w).slice(0, 3)).toEqual(['( ) None', '(x) Werewolf', '  [ ] Feral Rage'])
    })

    it('is under the box of its shape when no other shape is offered, and follows it in the same way', async () => {
      const w = block([{ ...WEREWOLF, excludes: [] }, { ...FERAL_RAGE, excludes: [] }, SHOUT])
      expect(states(w)).toEqual(['[ ] Werewolf', '  [ ] Feral Rage', '[ ] Shout'])
      await tick(w, 'Feral Rage')
      expect(states(w)).toEqual(['[x] Werewolf', '  [x] Feral Rage', '[ ] Shout'])
      await tick(w, 'Werewolf', false)
      expect(chosen()).toEqual([])
    })
  })

  it('reads the choice again when the character, the mode or the skills offered change', async () => {
    switchTimedSkill(MODE, '/Eikar', SHOUT, true)
    const w = block([SHOUT])
    await w.setProps({ characterId: '/Eikar' })
    expect(lines(w)[0]).toMatch(/^\[x\]/)
    await w.setProps({ mode: { ...MODE, hardcore: true } })
    expect(lines(w)[0]).toMatch(/^\[ \]/)
    // written by another part of the page
    switchTimedSkill({ ...MODE, hardcore: true }, '/Eikar', SHOUT, true)
    await w.setProps({ options: [{ ...SHOUT }] })
    expect(lines(w)[0]).toMatch(/^\[x\]/)
    expect(w.emitted('change')).toBeUndefined()
  })

  describe('chosen skill that does not count', () => {
    /** reasons of the lines that are dimmed */
    const dimmed = (w: W) => w.findAll('.inactive').map((l) => l.get('.reason').text())
    const choose = (...options: TimedSkillOption[]) => options.forEach((o) => switchTimedSkill(MODE, '/Picsou', o, true))

    it('stays ticked, dimmed, and names the shape that it needs', () => {
      choose(FERAL_RAGE)
      const w = block([WEREWOLF, WEREBEAR, asked(FERAL_RAGE, false)])
      expect(lines(w)[2]).toBe('  [x] Feral Rage · lvl 7 Needs Werewolf active')
      expect(dimmed(w)).toEqual(['Needs Werewolf active'])
    })

    it('is a line like the others as soon as its shape is picked, before the answer', async () => {
      choose(FERAL_RAGE)
      const w = block([WEREWOLF, WEREBEAR, asked(FERAL_RAGE, false)])
      await tick(w, 'Werewolf')
      expect(states(w).slice(1, 3)).toEqual(['(x) Werewolf', '  [x] Feral Rage'])
      expect(dimmed(w)).toEqual([])
    })

    it('is no longer dimmed as soon as it is unticked, before the answer', async () => {
      choose(FERAL_RAGE)
      const w = block([WEREWOLF, WEREBEAR, asked(FERAL_RAGE, false)])
      await tick(w, 'Feral Rage', false)
      expect(dimmed(w)).toEqual([])
    })
  })

  it('has only the skills that reach the mercenary in its tab, under the title that says whose they are', () => {
    const w = block(BARBARIAN, { mercenary: true })
    expect(w.get('legend').text()).toBe('Active skills of the character')
    expect(lines(w).map((l) => l.slice(0, 7))).toEqual(['[ ] Sho', '[ ] Bat'])
    expect(block(DRUID, { mercenary: true }).find('*').exists()).toBe(false)
  })

  describe('skills that the items of the mercenary cast', () => {
    const cast = (options: TimedSkillOption[], over = {}) => block(options, { what: 'mercenaryTimedSkills', ...over })

    it('are under a title of their own, whatever the weapon set shown, and speak of the mercenary', () => {
      const w = cast([TREACHERY_VENOM, TREACHERY_FADE], { weaponSet: 1 })
      expect(w.get('legend').text()).toBe('Active skills of the mercenary')
      expect(lines(w)).toEqual([
        '[ ] Venom · lvl 15 · Treachery, 25% on striking',
        '[ ] Fade · lvl 15 · Treachery, 5% when struck',
      ])
      store.status = { language: 'fr' } as Status
      const french = cast([TREACHERY_FADE])
      expect(french.get('legend').text()).toBe('Compétences actives du mercenaire')
      expect(lines(french)).toEqual(['[ ] Fade · niv. 15 · Treachery, 5 % quand il est touché'])
    })

    it('have a choice of their own, with groups as for the character', async () => {
      switchTimedSkill(MODE, '/Picsou', FORTITUDE_ARMOR, true)
      const frozen = { ...FROZEN_ARMOR, id: '40i', excludes: ['60i'] }
      const w = cast([{ ...FORTITUDE_ARMOR, excludes: ['40i'] }, frozen, TREACHERY_VENOM])
      expect(states(w)).toEqual(['[ ] Venom', '(x) None', '( ) Chilling Armor', '( ) Frozen Armor'])
      await tick(w, 'Frozen Armor')
      await tick(w, 'Venom')
      expect(timedSkillChoice(MODE, '/Picsou', 'mercenaryTimedSkills')).toEqual(['40i', '278i'])
      await tick(w, 'None')
      expect(timedSkillChoice(MODE, '/Picsou', 'mercenaryTimedSkills')).toEqual(['278i'])
      expect(chosen()).toEqual(['60i'])
      expect(w.emitted('change')).toHaveLength(3)
    })
  })

  it('draws the shape that an item gives alone as a box, and with the shapes of a Druid as one of them', () => {
    const delirium = timedSkill(400, 'Delirium transformation', { id: '400i', group: 3 })
    expect(states(block([delirium]))).toEqual(['[ ] Delirium transformation'])
    const shapes = DRUID.map((o) => (o.asksFor ? o : { ...o, excludes: [...o.excludes, '400i'] }))
    const w = block([...shapes, { ...delirium, excludes: ['223', '228', '232', '233'] }])
    expect(w.get('fieldset fieldset legend').text()).toBe('Shapes: only one at a time')
    expect(states(w)).toEqual([
      '(x) None',
      '( ) Werewolf',
      '  [ ] Feral Rage',
      '( ) Werebear',
      '  [ ] Maul',
      '( ) Delirium transformation',
    ])
  })

  it('writes its words in the language of the interface, and the names as received', () => {
    store.status = { language: 'fr', itemLanguage: 'en' } as Status
    switchTimedSkill(MODE, '/Picsou', FERAL_RAGE, true)
    const w = block([SHOUT, WEREWOLF, asked(FERAL_RAGE, false)])
    expect(w.get('legend').text()).toBe('Compétences actives')
    expect(lines(w)).toEqual([
      "[ ] Shout · niv. 13 (jeu d'armes II)",
      '[ ] Werewolf · niv. 7',
      '  [x] Feral Rage · niv. 7 Demande Werewolf actif',
    ])
    expect(block([SHOUT], { mercenary: true }).get('legend').text()).toBe('Compétences actives du personnage')
    const group = block(DRUID).get('fieldset fieldset')
    expect(group.get('legend').text()).toBe('Métamorphoses\u00a0: une seule à la fois')
    expect(group.get('label').text()).toBe('Aucune')
  })
})
