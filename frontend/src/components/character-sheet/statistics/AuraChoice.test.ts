/** @module-tag component */
import { mount } from '@vue/test-utils'
import { beforeEach, describe, expect, it } from 'vitest'
import { h } from 'vue'
import type { AuraOption, GameMode, Status } from '../../../api'
import { auraChoice, chooseOwnAura, switchAura } from '../../../auraChoice'
import { store } from '../../../store'
import AuraChoice from './AuraChoice.vue'

const SOFTCORE: GameMode = { gameKind: 'rotw', hardcore: false }
const HARDCORE: GameMode = { gameKind: 'rotw', hardcore: true }

/** item that gives an aura, worn in the slot `slot` (null: not worn) */
const source = (name: string, slot: number | null) => ({ name, itemId: name, slot })

const CONCENTRATION: AuraOption = {
  key: 'own:113',
  skillId: 113,
  name: 'Concentration',
  origin: 'own',
  levels: [20, 20],
  sources: [],
  levelSources: [],
}
const FANATICISM: AuraOption = {
  key: 'own:122',
  skillId: 122,
  name: 'Fanaticism',
  origin: 'own',
  levels: [18, 21],
  sources: [],
  levelSources: [],
}
const HOLY_FIRE: AuraOption = {
  key: 'item:102',
  skillId: 102,
  name: 'Holy Fire',
  origin: 'item',
  levels: [null, 14],
  sources: [source('Dragon', 12), source('Hand of Justice', 11)],
  levelSources: [],
}
const MIGHT: AuraOption = {
  key: 'mercenary:98',
  skillId: 98,
  name: 'Might',
  origin: 'mercenary',
  levels: [22, 22],
  sources: [],
  levelSources: [],
}
const PRIDE: AuraOption = {
  key: 'mercenaryItem:113',
  skillId: 113,
  name: 'Concentration',
  origin: 'mercenaryItem',
  levels: [17, 17],
  sources: [source('Pride', 4)],
  levelSources: [],
}
const ALL = [CONCENTRATION, FANATICISM, HOLY_FIRE, MIGHT, PRIDE]

const block = (options: AuraOption[], mode = SOFTCORE, characterId = '/Eikar', weaponSet = 1) =>
  mount(AuraChoice, {
    props: { options, mode, characterId, weaponSet, characterName: 'Valhara', mercenaryName: 'Ilzan' },
  })
type W = ReturnType<typeof block>
/** choices drawn, a box or a radio button each: the text of its label, `[x]` in front when it is ticked */
const choices = (w: W, type: 'radio' | 'checkbox') =>
  w.findAll('label').flatMap((label) => {
    const input = label.find<HTMLInputElement>(`input[type="${type}"]`)
    return input.exists() ? [`${input.element.checked ? '[x]' : '[ ]'} ${label.text().replace(/\s+/g, ' ')}`] : []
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

  it('offers one own aura at most, none at first, and every other aura, ticked at first', () => {
    const w = block(ALL)
    expect(w.findAll('legend').map((l) => l.text())).toEqual(['Active aura of the character', 'Other auras'])
    expect(choices(w, 'radio')).toEqual([
      '[x] None',
      '[ ] Concentration · lvl 20 · skill (Valhara)',
      '[ ] Fanaticism · lvl 18 (weapon set I) · lvl 21 (weapon set II) · skill (Valhara)',
    ])
    expect(choices(w, 'checkbox')).toEqual([
      '[x] Holy Fire · lvl 14 · Dragon (Valhara, left hand, weapon set II), ' +
        'Hand of Justice (Valhara, right hand, weapon set II)',
      '[x] Might · lvl 22 · mercenary (Ilzan)',
      '[x] Concentration · lvl 17 · Pride (Ilzan, right hand)',
    ])
  })

  it('tells the place of each item, and its weapon set only for a weapon or a shield of the character', () => {
    const from = (option: AuraOption, slot: number | null) =>
      choices(block([{ ...option, levels: [5, 5], sources: [source('Dream', slot)] }]), 'checkbox')[0]!.split(' · ')[2]
    expect(from(HOLY_FIRE, 1)).toBe('Dream (Valhara, head)')
    expect(from(HOLY_FIRE, 3)).toBe('Dream (Valhara, body armor)')
    expect(from(HOLY_FIRE, 5)).toBe('Dream (Valhara, left hand, weapon set I)')
    expect(from(HOLY_FIRE, null)).toBe('Dream (Valhara)')
    expect(from(PRIDE, 1)).toBe('Dream (Ilzan, head)')
    expect(from(PRIDE, 5)).toBe('Dream (Ilzan, left hand)')
  })

  it('names two items of the same name apart, and keeps a level per set when they give more in one', () => {
    const dream = { ...HOLY_FIRE, levels: [15, 30], sources: [source('Dream', 1), source('Dream', 12)] }
    expect(choices(block([dream]), 'checkbox')).toEqual([
      '[x] Holy Fire · lvl 15 (weapon set I) · lvl 30 (weapon set II) · Dream (Valhara, head), ' +
        'Dream (Valhara, left hand, weapon set II)',
    ])
  })

  it('does not name the items that only raise the level', () => {
    const levelSources = [source('Harlequin Crest', 1)]
    const w = block([
      { ...CONCENTRATION, levelSources },
      { ...MIGHT, levelSources },
    ])
    expect(w.text()).not.toContain('Harlequin Crest')
  })

  it('shows in blue the level of an aura given by an item, and only this one', () => {
    const levels = block(ALL).findAll('.level')
    expect(levels.map((l) => `${l.text()}${l.classes('from-item') ? ' blue' : ''}`)).toEqual([
      'lvl 20',
      'lvl 18 (weapon set I) · lvl 21 (weapon set II)',
      'lvl 14 blue',
      'lvl 22',
      'lvl 17 blue',
    ])
  })

  it('shows the choice remembered for the character, and an own aura that is gone as none', () => {
    chooseOwnAura(SOFTCORE, '/Eikar', 'own:113')
    switchAura(SOFTCORE, '/Eikar', 'mercenary:98', false)
    const ticked = (w: W) => w.findAll<HTMLInputElement>('input').map((i) => i.element.checked)
    expect(ticked(block(ALL))).toEqual([false, true, false, true, false, true])
    expect(ticked(block([FANATICISM, MIGHT]))).toEqual([true, false, false])
  })

  it('remembers each choice for the character, in its game mode', async () => {
    const w = block(ALL)
    await tick(w, 'Fanaticism')
    await tick(w, 'Might', false)
    expect(auraChoice(SOFTCORE, '/Eikar')).toEqual({ own: 'own:122', off: ['mercenary:98'] })
    expect(choices(w, 'radio').map((c) => c.slice(0, 7))).toEqual(['[ ] Non', '[ ] Con', '[x] Fan'])
    expect(choices(w, 'checkbox').map((c) => c.slice(0, 7))).toEqual(['[x] Hol', '[ ] Mig', '[x] Con'])
    await tick(w, 'None')
    await tick(w, 'Might')
    expect(auraChoice(SOFTCORE, '/Eikar')).toEqual({ own: null, off: [] })
    expect(auraChoice(HARDCORE, '/Eikar')).toEqual({ own: null, off: [] })
  })

  it('gives the auras that count at first, then after each change only', async () => {
    const w = block([CONCENTRATION, MIGHT])
    expect(emitted(w)).toEqual(['mercenary:98'])
    await tick(w, 'Concentration')
    await tick(w, 'Might', false)
    await tick(w, 'None')
    expect(emitted(w)).toEqual(['mercenary:98', 'mercenary:98,own:113', 'own:113', ''])
    await w.setProps({ options: [{ ...CONCENTRATION }, { ...MIGHT }] })
    expect(emitted(w)).toHaveLength(4)
  })

  it('gives an empty text at first when no aura is offered', () => {
    expect(emitted(block([]))).toEqual([''])
  })

  it('reads the choice again when the character, the mode or the auras offered change', async () => {
    chooseOwnAura(SOFTCORE, '/Valhara', 'own:113')
    chooseOwnAura(HARDCORE, '/Valhara', 'own:122')
    const w = block(ALL.slice(0, 2))
    await w.setProps({ characterId: '/Valhara' })
    await w.setProps({ mode: HARDCORE })
    expect(emitted(w)).toEqual(['', 'own:113', 'own:122'])
    expect(choices(w, 'radio')[2]).toMatch(/^\[x\] Fanaticism/)
    // written by another part of the page
    chooseOwnAura(HARDCORE, '/Valhara', 'own:113')
    await w.setProps({ options: [CONCENTRATION, FANATICISM, MIGHT] })
    expect(emitted(w).at(-1)).toBe('mercenary:98,own:113')
  })

  it('has a part only for the auras offered, and keeps the choices of two blocks apart', () => {
    const own = block([CONCENTRATION])
    const others = block([MIGHT])
    expect(own.findAll('legend').map((l) => l.text())).toEqual(['Active aura of the character'])
    expect(others.findAll('legend').map((l) => l.text())).toEqual(['Other auras'])
    const app = mount({ render: () => [0, 1].map(() => h(AuraChoice, { ...own.props() })) })
    const names = app.findAll('input[type="radio"]').map((i) => i.attributes('name'))
    expect([names[0] === names[1], names[1] === names[2]]).toEqual([true, false])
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
      expect(choices(w, 'checkbox')[0]).toMatch(/^\[ \] Holy Fire/)
      await w.setProps({ weaponSet: 1 })
      expect(choices(w, 'checkbox')[0]).toMatch(/^\[ \] Holy Fire/)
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

  it('writes its words in the language of the interface, and the names as received', () => {
    store.status = { language: 'fr', itemLanguage: 'fr' } as Status
    const w = block(ALL)
    expect(w.findAll('legend').map((l) => l.text())).toEqual(['Aura active du personnage', 'Autres auras'])
    expect(choices(w, 'radio')[0]).toBe('[x] Aucune')
    expect(choices(w, 'radio')[2]).toBe(
      "[ ] Fanaticism · niv. 18 (jeu d'armes I) · niv. 21 (jeu d'armes II) · compétence (Valhara)",
    )
    expect(choices(w, 'checkbox')).toEqual([
      "[x] Holy Fire · niv. 14 · Dragon (Valhara, main gauche, jeu d'armes II), " +
        "Hand of Justice (Valhara, main droite, jeu d'armes II)",
      '[x] Might · niv. 22 · mercenaire (Ilzan)',
      '[x] Concentration · niv. 17 · Pride (Ilzan, main droite)',
    ])
  })

  it('keeps the names as received, in the language of the items, and "None" in the language of the interface', () => {
    const texts = () => {
      const w = block([{ ...CONCENTRATION, name: 'As received' }, MIGHT])
      return [...w.findAll('legend').map((l) => l.text()), ...choices(w, 'radio'), ...choices(w, 'checkbox')]
    }
    store.status = { language: 'fr', itemLanguage: 'en' } as Status
    expect(texts()).toEqual([
      'Aura active du personnage',
      'Autres auras',
      '[x] Aucune',
      '[ ] As received · niv. 20 · compétence (Valhara)',
      '[x] Might · niv. 22 · mercenaire (Ilzan)',
    ])
    store.status = { language: 'en', itemLanguage: 'fr' } as Status
    expect(texts()).toEqual([
      'Active aura of the character',
      'Other auras',
      '[x] None',
      '[ ] As received · lvl 20 · skill (Valhara)',
      '[x] Might · lvl 22 · mercenary (Ilzan)',
    ])
  })
})
