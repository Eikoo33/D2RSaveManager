/** @module-tag component */
import { mount } from '@vue/test-utils'
import { beforeEach, describe, expect, it } from 'vitest'
import type { AuraOption, GameMode, Status } from '../../../api'
import { auraChoice, switchAura } from '../../../auraChoice'
import { store } from '../../../store'
import AuraChoice from './AuraChoice.vue'

const SOFTCORE: GameMode = { gameKind: 'rotw', hardcore: false }
const HARDCORE: GameMode = { gameKind: 'rotw', hardcore: true }

/** item that gives an aura, worn in the slot `slot` (null: not worn) */
const source = (name: string, slot: number | null) => ({ name, itemId: name, slot })

const HOLY_FIRE: AuraOption = {
  key: 'item:102',
  skillId: 102,
  name: 'Holy Fire',
  origin: 'item',
  levels: [null, 14],
  sources: [source('Dragon', 12), source('Hand of Justice', 11)],
  levelSources: [],
  reachesCharacter: true,
  reachesMercenary: true,
}
const MIGHT: AuraOption = {
  key: 'mercenary:98',
  skillId: 98,
  name: 'Might',
  origin: 'mercenary',
  levels: [22, 22],
  sources: [],
  levelSources: [],
  reachesCharacter: true,
  reachesMercenary: true,
}
const PRIDE: AuraOption = {
  key: 'mercenaryItem:113',
  skillId: 113,
  name: 'Concentration',
  origin: 'mercenaryItem',
  levels: [17, 17],
  sources: [source('Pride', 4)],
  levelSources: [],
  reachesCharacter: true,
  reachesMercenary: true,
}
const ALL = [HOLY_FIRE, MIGHT, PRIDE]

const block = (options: AuraOption[], mode = SOFTCORE, characterId = '/Eikar', weaponSet = 1) =>
  mount(AuraChoice, {
    props: { options, mode, characterId, weaponSet, characterName: 'Valhara', mercenaryName: 'Ilzan' },
  })
type W = ReturnType<typeof block>
/** choices drawn, a box each: the text of its label, `[x]` in front when it is ticked */
const choices = (w: W) =>
  w.findAll('label').map((label) => {
    const { checked } = label.get<HTMLInputElement>('input[type="checkbox"]').element
    return `${checked ? '[x]' : '[ ]'} ${label.text().replace(/\s+/g, ' ')}`
  })
/** ticks or unticks the choice whose label starts with `name` */
const tick = (w: W, name: string, on = true) =>
  w
    .findAll('label')
    .find((label) => label.text().startsWith(name))!
    .get('input')
    .setValue(on)
const emitted = (w: W) => (w.emitted('change') ?? []).map(([auras]) => auras)

beforeEach(() => {
  localStorage.clear()
  store.status = { language: 'en' } as Status
})

describe('choice of the auras that count', () => {
  it('draws nothing without an aura', () => {
    const w = block([])
    expect(w.find('*').exists()).toBe(false)
  })

  it('offers a box for every aura, ticked at first', () => {
    const w = block(ALL)
    expect(w.findAll('legend').map((l) => l.text())).toEqual(['Other auras'])
    expect(choices(w)).toEqual([
      '[x] Holy Fire · lvl 14 · Dragon (Valhara, left hand, weapon set II), ' +
        'Hand of Justice (Valhara, right hand, weapon set II)',
      '[x] Might · lvl 22 · mercenary (Ilzan)',
      '[x] Concentration · lvl 17 · Pride (Ilzan, right hand)',
    ])
  })

  it('tells the place of each item, and its weapon set only for a weapon or a shield of the character', () => {
    const from = (option: AuraOption, slot: number | null) =>
      choices(block([{ ...option, levels: [5, 5], sources: [source('Dream', slot)] }]))[0]!.split(' · ')[2]
    expect(from(HOLY_FIRE, 1)).toBe('Dream (Valhara, head)')
    expect(from(HOLY_FIRE, 3)).toBe('Dream (Valhara, body armor)')
    expect(from(HOLY_FIRE, 5)).toBe('Dream (Valhara, left hand, weapon set I)')
    expect(from(HOLY_FIRE, null)).toBe('Dream (Valhara)')
    expect(from(PRIDE, 1)).toBe('Dream (Ilzan, head)')
    expect(from(PRIDE, 5)).toBe('Dream (Ilzan, left hand)')
  })

  it('names two items of the same name apart, and keeps a level per set when they give more in one', () => {
    const dream = { ...HOLY_FIRE, levels: [15, 30], sources: [source('Dream', 1), source('Dream', 12)] }
    expect(choices(block([dream]))).toEqual([
      '[x] Holy Fire · lvl 15 (weapon set I) · lvl 30 (weapon set II) · Dream (Valhara, head), ' +
        'Dream (Valhara, left hand, weapon set II)',
    ])
  })

  it('does not name the items that only raise the level', () => {
    const levelSources = [source('Harlequin Crest', 1)]
    const w = block([{ ...MIGHT, levelSources }])
    expect(w.text()).not.toContain('Harlequin Crest')
  })

  it('shows in blue the level of an aura given by an item, and only this one', () => {
    const levels = block(ALL).findAll('.level')
    expect(levels.map((l) => `${l.text()}${l.classes('from-item') ? ' blue' : ''}`)).toEqual([
      'lvl 14 blue',
      'lvl 22',
      'lvl 17 blue',
    ])
  })

  it('shows the choice remembered for the character', () => {
    switchAura(SOFTCORE, '/Eikar', 'mercenary:98', false)
    expect(choices(block(ALL)).map((c) => c.slice(0, 7))).toEqual(['[x] Hol', '[ ] Mig', '[x] Con'])
  })

  it('remembers each choice for the character, in its game mode', async () => {
    const w = block(ALL)
    await tick(w, 'Might', false)
    expect(auraChoice(SOFTCORE, '/Eikar')).toEqual({ off: ['mercenary:98'] })
    expect(choices(w).map((c) => c.slice(0, 7))).toEqual(['[x] Hol', '[ ] Mig', '[x] Con'])
    await tick(w, 'Might')
    expect(auraChoice(SOFTCORE, '/Eikar')).toEqual({ off: [] })
    expect(auraChoice(HARDCORE, '/Eikar')).toEqual({ off: [] })
  })

  it('gives the auras that count at first, then after each change only', async () => {
    const w = block([HOLY_FIRE, MIGHT])
    expect(emitted(w)).toEqual(['item:102,mercenary:98'])
    await tick(w, 'Might', false)
    await tick(w, 'Holy Fire', false)
    expect(emitted(w)).toEqual(['item:102,mercenary:98', 'item:102', ''])
    await w.setProps({ options: [{ ...HOLY_FIRE }, { ...MIGHT }] })
    expect(emitted(w)).toHaveLength(3)
  })

  it('gives an empty text at first when no aura is offered', () => {
    expect(emitted(block([]))).toEqual([''])
  })

  it('reads the choice again when the character, the mode or the auras offered change', async () => {
    switchAura(SOFTCORE, '/Valhara', 'item:102', false)
    switchAura(HARDCORE, '/Valhara', 'mercenary:98', false)
    const w = block([HOLY_FIRE, MIGHT])
    await w.setProps({ characterId: '/Valhara' })
    await w.setProps({ mode: HARDCORE })
    expect(emitted(w)).toEqual(['item:102,mercenary:98', 'mercenary:98', 'item:102'])
    expect(choices(w)[1]).toMatch(/^\[ \] Might/)
    // written by another part of the page
    switchAura(HARDCORE, '/Valhara', 'item:102', false)
    await w.setProps({ options: ALL })
    expect(emitted(w).at(-1)).toBe('mercenaryItem:113')
  })

  describe('aura of an item that only one weapon set gives', () => {
    const shown = (weaponSet: number, options = ALL) => block(options, SOFTCORE, '/Eikar', weaponSet)
    /** labels greyed: their name, then their tooltip */
    const greyed = (w: W) =>
      w
        .findAll('label.away')
        .map((label) => [
          label.get('span').text().split(' ·')[0],
          label.attributes('title'),
          label.get('input').element.disabled,
        ])
    const disabled = (w: W) => w.findAll('input').filter((i) => i.element.disabled)

    it('is greyed and cannot be clicked while the sheet shows the other set', async () => {
      const w = shown(0)
      expect(greyed(w)).toEqual([
        ['Holy Fire', 'This aura comes from weapon set II. Show this set to choose it.', true],
      ])
      expect(disabled(w)).toHaveLength(1)
      await w.setProps({ weaponSet: 1 })
      expect(greyed(w)).toEqual([])
      expect(disabled(w)).toHaveLength(0)
      expect(w.findAll('label[title]')).toHaveLength(0)
      await w.setProps({ options: [{ ...HOLY_FIRE, levels: [14, null] }] })
      expect(greyed(w)[0]![1]).toBe('This aura comes from weapon set I. Show this set to choose it.')
    })

    it('stays a normal choice when the set shown gives it too, at another level', () => {
      expect(greyed(shown(0, [{ ...HOLY_FIRE, levels: [3, 14] }]))).toEqual([])
    })

    it('keeps its tick, remembered, from one set to the other, without asking for the values again', async () => {
      const w = shown(1)
      await tick(w, 'Holy Fire', false)
      const asked = emitted(w).length
      await w.setProps({ weaponSet: 0 })
      expect(choices(w)[0]).toMatch(/^\[ \] Holy Fire/)
      await w.setProps({ weaponSet: 1 })
      expect(choices(w)[0]).toMatch(/^\[ \] Holy Fire/)
      expect(emitted(w)).toHaveLength(asked)
      expect(auraChoice(SOFTCORE, '/Eikar').off).toEqual(['item:102'])
    })

    it('says why in French', () => {
      store.status = { language: 'fr' } as Status
      expect(greyed(shown(0))[0]![1]).toBe(
        "Cette aura vient du jeu d'armes II. Affichez ce jeu pour la choisir.",
      )
    })
  })

  describe('aura without an effect in a tab', () => {
    const HOLY_SHOCK = { ...HOLY_FIRE, key: 'item:118', name: 'Holy Shock', reachesMercenary: false }
    const HOLY_FREEZE = { ...MIGHT, key: 'mercenary:114', name: 'Holy Freeze', reachesCharacter: false }
    const OPTIONS = [HOLY_SHOCK, HOLY_FREEZE, PRIDE]
    const names = (w: W) => choices(w).map((c) => c.split(' ·')[0])
    const inTab = async (mercenary: boolean, options = OPTIONS) => {
      const w = block(options)
      await w.setProps({ mercenary })
      return w
    }

    it('is not drawn there: each tab has the auras that reach its wearer', async () => {
      expect(names(await inTab(false))).toEqual(['[x] Holy Shock', '[x] Concentration'])
      expect(names(await inTab(true))).toEqual(['[x] Holy Freeze', '[x] Concentration'])
    })

    it('keeps its state when another one is ticked there, and stays among those that count', async () => {
      switchAura(SOFTCORE, '/Eikar', 'mercenary:114', false)
      const w = await inTab(false)
      expect(emitted(w)).toEqual(['item:118,mercenaryItem:113'])
      await tick(w, 'Concentration', false)
      expect(emitted(w).at(-1)).toBe('item:118')
      expect(names(await inTab(true))).toEqual(['[ ] Holy Freeze', '[ ] Concentration'])
      expect(emitted(await inTab(true))).toEqual(['item:118'])
    })

    it('leaves the tab without a block when it is the only one, its choice still told', async () => {
      const w = await inTab(true, [HOLY_SHOCK])
      expect(w.find('*').exists()).toBe(false)
      expect(emitted(w)).toEqual(['item:118'])
    })
  })

  it('writes its words in the language of the interface, and the names as received', () => {
    store.status = { language: 'fr', itemLanguage: 'fr' } as Status
    const w = block(ALL)
    expect(w.findAll('legend').map((l) => l.text())).toEqual(['Autres auras'])
    expect(choices(w)).toEqual([
      "[x] Holy Fire · niv. 14 · Dragon (Valhara, main gauche, jeu d'armes II), " +
        "Hand of Justice (Valhara, main droite, jeu d'armes II)",
      '[x] Might · niv. 22 · mercenaire (Ilzan)',
      '[x] Concentration · niv. 17 · Pride (Ilzan, main droite)',
    ])
  })

  it('keeps the names as received, in the language of the items', () => {
    const texts = () => {
      const w = block([{ ...MIGHT, name: 'As received' }])
      return [...w.findAll('legend').map((l) => l.text()), ...choices(w)]
    }
    store.status = { language: 'fr', itemLanguage: 'en' } as Status
    expect(texts()).toEqual(['Autres auras', '[x] As received · niv. 22 · mercenaire (Ilzan)'])
    store.status = { language: 'en', itemLanguage: 'fr' } as Status
    expect(texts()).toEqual(['Other auras', '[x] As received · lvl 22 · mercenary (Ilzan)'])
  })
})
