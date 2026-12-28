/** @module-tag component */
import { mount } from '@vue/test-utils'
import { beforeEach, describe, expect, it } from 'vitest'
import type { DescribedItem, Status } from '../../../api'
import type { ComparedLines } from '../../../cardPair'
import { itemTypeIcon } from '../../../itemTypeIcons'
import { store } from '../../../store'
import ItemTooltip, { type Wearer } from './ItemTooltip.vue'

function item(over: Partial<DescribedItem> = {}): DescribedItem {
  return {
    name: 'Bloodletter',
    baseName: 'Gladius',
    code: 'hax',
    category: 'weap',
    categoryLabel: 'Sword',
    quality: 'unique',
    qualityLabel: 'Unique',
    tier: null,
    runeword: false,
    ethereal: false,
    identified: true,
    itemLevel: 1,
    levelReq: null,
    strengthReq: null,
    dexterityReq: null,
    requiredClass: null,
    defense: null,
    durability: null,
    maxDurability: null,
    quantity: null,
    sockets: 0,
    properties: [],
    setBonuses: [],
    socketed: [],
    setKey: null,
    setItemId: null,
    uniqueId: null,
    invWidth: 1,
    invHeight: 3,
    graphic: null,
    equipSlots: [4, 5, 11, 12],
    ...over,
  }
}

const rune = (code: string, name: string) => item({ code, name, baseName: name, quality: 'normal', category: 'rune' })

const tip = (it: DescribedItem, wearer?: Wearer) => mount(ItemTooltip, { props: { item: it, wearer } })

/** texts of the ordinary lines of the card */
const lines = (w: ReturnType<typeof tip>) => w.findAll('.line').map((l) => [l.text(), l.classes()])

beforeEach(() => {
  // the interface in French, the items in English: the card follows the language of the items
  store.status = { language: 'fr', itemLanguage: 'en' } as Status
})

describe('card of an item', () => {
  it('shows the real image at the scale of its inventory size, 28 px per cell', () => {
    const w = tip(item())
    const picture = w.get('.picture')
    expect(picture.classes()).toEqual(['picture', 'q-unique'])
    expect(picture.attributes('style')).toBe('width: 28px; height: 84px;')
    expect(picture.attributes('aria-hidden')).toBe('true')
    expect(picture.get('img').attributes('src')).toMatch(/\/bases\/handaxe\.png$/)
    expect(w.get('.tooltip').classes()).toEqual(['tooltip'])
    expect(tip(item({ invWidth: null })).get('.picture').attributes('style')).toBe('width: 28px; height: 84px;')
    expect(tip(item({ invWidth: 2, invHeight: null })).get('.picture').attributes('style')).toBe(
      'width: 56px; height: 28px;',
    )
  })

  it('draws the pictogram of the category over a cell and a half when the item has no image', () => {
    const ring = item({ code: 'zzz', category: 'ring' })
    const icon = itemTypeIcon('zzz', 'ring')
    const w = tip(ring)
    expect(w.get('.picture').attributes('style')).toBe('width: 42px; height: 42px;')
    expect(w.find('.picture img').exists()).toBe(false)
    expect(w.findAll('.picture svg path').map((p) => p.attributes('d'))).toEqual(icon.kind === 'svg' ? icon.paths : [])
  })

  it('shows the name in the colour of the quality, the base in the same colour, and the quality and the type', () => {
    const w = tip(item())
    expect(w.get('.name').text()).toBe('Bloodletter')
    expect(w.get('.name').classes()).toEqual(['name', 'q-unique'])
    expect(w.get('.base').text()).toBe('Gladius')
    expect(w.get('.base').classes()).toEqual(['base', 'q-unique'])
    expect(w.get('.meta').text()).toBe('Unique · Sword')
  })

  it('adds the tier of the base and the level of the item, in the language of the items', () => {
    expect(tip(item({ tier: 'exceptional', itemLevel: 85 })).get('.meta').text()).toBe(
      'Unique · Sword · Exceptional · iLvl 85',
    )
    store.status = { language: 'en', itemLanguage: 'fr' } as Status
    expect(tip(item({ tier: 'elite' })).get('.meta').text()).toBe('Unique · Sword · Élite')
  })

  it('does not show the base when it has the name of the item', () => {
    expect(tip(item({ name: 'Gladius', quality: 'normal' })).find('.base').exists()).toBe(false)
  })

  it('writes the name of a rune in orange, its image tinted the same', () => {
    const w = tip(rune('r07', 'Tal Rune'))
    expect(w.get('.name').classes()).toEqual(['name', 'q-rune'])
    expect(w.get('.picture').classes()).toEqual(['picture', 'q-rune'])
  })

  it('greys the base of a normal item', () => {
    const w = tip(item({ name: 'Superior Gladius', quality: 'normal' }))
    expect(w.get('.base').classes()).toEqual(['base', 'q-inferior'])
  })

  it('shows the runes of a runeword in order, as images, or by their name without an image', () => {
    const w = tip(
      item({
        name: 'Spirit',
        quality: 'normal',
        runeword: true,
        sockets: 2,
        socketed: [rune('r07', 'Tal Rune'), rune('zzz', 'Rune inconnue')],
      }),
    )
    expect(w.get('.name').classes()).toEqual(['name', 'q-runeword'])
    expect(w.get('.base').classes()).toEqual(['base', 'q-inferior'])
    const runes = w.findAll('.runes .rune')
    expect(runes.map((r) => r.attributes('title'))).toEqual(['Tal Rune', 'Rune inconnue'])
    expect(runes[0].get('img').attributes('src')).toMatch(/\/items\/r07\.png$/)
    expect(runes[0].get('img').attributes('alt')).toBe('Tal Rune')
    expect(runes[0].find('.rune-text').exists()).toBe(false)
    expect(runes[1].find('img').exists()).toBe(false)
    expect(runes[1].get('.rune-text').text()).toBe('Rune inconnue')
  })

  it('shows no runes for a socketed item that is not a runeword', () => {
    expect(tip(item({ sockets: 1, socketed: [rune('r07', 'Tal Rune')] })).find('.runes').exists()).toBe(false)
  })

  it('lists the defence, durability, quantity, required level and unidentified item', () => {
    const w = tip(item({ defense: 0, durability: 12, maxDurability: 30, quantity: 0, levelReq: 15, identified: false }))
    expect(lines(w)).toEqual([
      ['Defense: 0', ['line']],
      ['Durability: 12 of 30', ['line']],
      ['Quantity: 0', ['line']],
      ['Required Level: 15', ['line']],
      ['Unidentified', ['line', 'warn']],
    ])
    store.status = { language: 'en', itemLanguage: 'fr' } as Status
    expect(lines(tip(item({ defense: 120 })))).toEqual([['Défense : 120', ['line']]])
  })

  it('shows none of these lines when they do not apply', () => {
    expect(lines(tip(item({ maxDurability: 0, levelReq: 0, strengthReq: 0, dexterityReq: 0 })))).toEqual([])
  })

  it('shows the requirements in the order of the game: class, dexterity, strength, then level', () => {
    const bow = item({
      levelReq: 15,
      strengthReq: 25,
      dexterityReq: 50,
      requiredClass: { id: 0, name: 'Amazon' },
      quantity: 3,
      identified: false,
    })
    expect(lines(tip(bow))).toEqual([
      ['Quantity: 3', ['line']],
      ['(Amazon Only)', ['line']],
      ['Required Dexterity: 50', ['line']],
      ['Required Strength: 25', ['line']],
      ['Required Level: 15', ['line']],
      ['Unidentified', ['line', 'warn']],
    ])
    store.status = { language: 'en', itemLanguage: 'fr' } as Status
    const fr = item({ strengthReq: 25, dexterityReq: 50, requiredClass: { id: 0, name: 'Amazone' } })
    expect(lines(tip(fr))).toEqual([
      ['(Amazone uniquement)', ['line']],
      ['Dextérité requise : 50', ['line']],
      ['Force requise : 25', ['line']],
    ])
  })

  it('draws in red each requirement that the wearer does not meet, and only it', () => {
    const necro = { id: 2, name: 'Necromancer' }
    const req = item({ levelReq: 30, strengthReq: 100, dexterityReq: 80, requiredClass: necro })
    const short = { level: 29, strength: 99, dexterity: 79, classId: 1 }
    expect(lines(tip(req, short))).toEqual([
      ['(Necromancer Only)', ['line', 'unmet']],
      ['Required Dexterity: 80', ['line', 'unmet']],
      ['Required Strength: 100', ['line', 'unmet']],
      ['Required Level: 30', ['line', 'unmet']],
    ])
    const exact = { level: 30, strength: 100, dexterity: 80, classId: 2 }
    expect(lines(tip(req, exact)).map(([, c]) => c)).toEqual([['line'], ['line'], ['line'], ['line']])
  })

  it('never checks the class of a wearer without a class (mercenary)', () => {
    const req = item({ levelReq: 30, requiredClass: { id: 2, name: 'Necromancer' } })
    const merc = { level: 29, strength: 0, dexterity: 0, classId: null }
    expect(lines(tip(req, merc))).toEqual([
      ['(Necromancer Only)', ['line']],
      ['Required Level: 30', ['line', 'unmet']],
    ])
  })

  it('lists the properties, then the set bonuses', () => {
    const w = tip(item({ properties: ['+20% Enhanced Damage', '+10 to Life'], setBonuses: ['+50 to Mana (2 Items)'] }))
    expect(w.findAll('.props > div').map((d) => d.text())).toEqual(['+20% Enhanced Damage', '+10 to Life'])
    expect(w.get('.set .set-title').text()).toBe('Set bonuses')
    expect(w.findAll('.set > div:not(.set-title)').map((d) => d.text())).toEqual(['+50 to Mana (2 Items)'])
    expect(tip(item()).find('.props').exists()).toBe(false)
    expect(tip(item()).find('.set').exists()).toBe(false)
  })

  it('tells an ethereal item, a socketed one, or both', () => {
    const state = (over: Partial<DescribedItem>) => tip(item(over)).get('.props').text()
    expect(state({ ethereal: true, sockets: 4 })).toBe('Ethereal (Cannot be Repaired), Socketed (4)')
    expect(state({ ethereal: true })).toBe('Ethereal (Cannot be Repaired)')
    expect(state({ sockets: 3 })).toBe('Socketed (3)')
  })

  it('details the socketed items, with their quality and their properties when they have some', () => {
    const jewel = item({
      name: 'Rainbow Facet',
      quality: 'unique',
      properties: ['+5% to Fire Skill Damage', '-5% Enemy Fire Resistance'],
    })
    const w = tip(item({ sockets: 2, socketed: [jewel, rune('r07', 'Tal Rune')] }))
    expect(w.get('.sockets .set-title').text()).toBe('Socketed')
    const sockets = w.findAll('.socket')
    expect(sockets.map((s) => s.text())).toEqual([
      'Rainbow Facet — +5% to Fire Skill Damage, -5% Enemy Fire Resistance',
      'Tal Rune',
    ])
    expect(sockets.map((s) => s.get('span').classes())).toEqual([['q-unique'], ['q-rune']])
    expect(sockets[1].find('.faint').exists()).toBe(false)
    expect(tip(item()).find('.sockets').exists()).toBe(false)
  })

  it('keeps only its picture, its name, the runes of a runeword, its base and its quality when it is compact', async () => {
    const full = item({
      runeword: true,
      defense: 120,
      durability: 10,
      maxDurability: 20,
      levelReq: 69,
      identified: false,
      sockets: 1,
      properties: ['+2 to All Skills'],
      setBonuses: ['+50 to Life'],
      socketed: [rune('r09', 'Ort')],
    })
    const w = mount(ItemTooltip, { props: { item: full, compact: true } })
    const parts = () => [...w.element.children].map((el) => el.classList[0])
    expect(parts()).toEqual(['picture', 'name', 'runes', 'base', 'meta'])
    expect(w.findAll('.rune').map((r) => r.attributes('title'))).toEqual(['Ort'])
    await w.setProps({ compact: false })
    expect(parts()).toEqual([
      ...['picture', 'name', 'runes', 'base', 'meta'],
      ...['line', 'line', 'line', 'line', 'props', 'props', 'set', 'sockets'],
    ])
  })
})

describe('card of an item without comparison', () => {
  // written before the comparison of two copies came: nothing of it may show here
  it('keeps the page it has always had', () => {
    const jewel = item({ name: 'Rainbow Facet', quality: 'unique', category: 'jewl', properties: ['+1 to Life'] })
    const w = tip(
      item({
        defense: 42,
        durability: 16,
        maxDurability: 18,
        quantity: 3,
        dexterityReq: 20,
        strengthReq: 95,
        levelReq: 45,
        requiredClass: { id: 1, name: 'Sorceress' },
        identified: false,
        properties: ['Indestructible', '+50 to Life'],
        ethereal: true,
        sockets: 2,
        setBonuses: ['+15 to Dexterity'],
        socketed: [jewel, rune('r01', 'El Rune')],
      }),
      { level: 1, strength: 100, dexterity: 100, classId: 1 },
    )
    expect(w.html().replace(/ data-v-\w+(="")?/g, '')).toMatchInlineSnapshot(`
      "<div class="tooltip">
        <div class="picture q-unique" style="width: 28px; height: 84px;" aria-hidden="true"><img src="/src/assets/bases/handaxe.png" alt=""></div>
        <div class="name q-unique">Bloodletter</div>
        <!--v-if-->
        <div class="base q-unique">Gladius</div>
        <div class="meta">Unique · Sword</div>
        <div class="line">Defense: 42</div>
        <div class="line">Durability: 16 of 18</div>
        <div class="line">Quantity: 3</div>
        <div class="line">(Sorceress Only)</div>
        <div class="line">Required Dexterity: 20</div>
        <div class="line">Required Strength: 95</div>
        <div class="line unmet">Required Level: 45</div>
        <div class="line warn">Unidentified</div>
        <div class="props">
          <div>Indestructible</div>
          <div>+50 to Life</div>
        </div>
        <div class="props">
          <div>Ethereal (Cannot be Repaired), Socketed (2)</div>
        </div>
        <div class="set">
          <div class="set-title">Set bonuses</div>
          <div>+15 to Dexterity</div>
        </div>
        <div class="sockets">
          <div class="set-title">Socketed</div>
          <div class="socket"><span class="q-unique">Rainbow Facet</span><span class="faint"> — +1 to Life</span></div>
          <div class="socket"><span class="q-rune">El Rune</span>
            <!--v-if-->
          </div>
        </div>
      </div>"
    `)
  })
})

describe('card of an item compared with another copy', () => {
  const compared = (over: Partial<DescribedItem>, lines: ComparedLines) =>
    mount(ItemTooltip, { props: { item: item(over), compared: lines } })
  /** row and text of each line that has a row of its own, top to bottom */
  const rows = (w: ReturnType<typeof compared>) =>
    w
      .findAll<HTMLElement>('.tooltip *')
      .filter(({ element }) => element.style.gridRow)
      .map((part) => [part.element.style.gridRow, part.text()])

  it('gives each part its row, the lines of its lists the ones they share with the other copy', () => {
    const w = compared(
      {
        ...{ runeword: true, defense: 42, durability: 16, maxDurability: 18, quantity: 3 },
        ...{ dexterityReq: 20, strengthReq: 95, levelReq: 45, requiredClass: { id: 1, name: 'Sorceress' } },
        ...{ identified: false, properties: ['Indestructible', '+50 to Life'], sockets: 1 },
        ...{ setBonuses: ['+15 to Dexterity'], socketed: [rune('r01', 'El Rune')] },
      },
      {
        gaps: {},
        rows: {
          ...{ 'properties-0': 'properties-0', 'properties-1': 'properties-2' },
          ...{ 'setBonuses-0': 'setBonuses-1', 'socketed-0': 'socketed-3' },
        },
      },
    )
    expect(w.classes()).toContain('aligned')
    expect(rows(w)).toEqual([
      ['picture', ''],
      ['name', 'Bloodletter'],
      ['runes', ''],
      ['base', 'Gladius'],
      ['meta', 'Unique · Sword'],
      ['defense', 'Defense: 42'],
      ['durability', 'Durability: 16 of 18'],
      ['quantity', 'Quantity: 3'],
      ['class', '(Sorceress Only)'],
      ['dexterity', 'Required Dexterity: 20'],
      ['strength', 'Required Strength: 95'],
      ['level', 'Required Level: 45'],
      ['unidentified', 'Unidentified'],
      ['properties-0', 'Indestructible'],
      ['properties-2', '+50 to Life'],
      ['sockets', 'Socketed (1)'],
      ['set', 'Set bonuses'],
      ['setBonuses-1', '+15 to Dexterity'],
      ['socketed', 'Socketed'],
      ['socketed-3', 'El Rune'],
    ])
  })

  it('highlights the lines that differ, each with its distance', () => {
    const w = compared(
      { defense: 42, properties: ['Indestructible', 'Fire Resist +44%'], setBonuses: ['+15 to Dexterity'] },
      {
        gaps: {
          defense: { tone: 'worse', gaps: [5] },
          'properties-1': { tone: 'worse', gaps: [3] },
          'setBonuses-0': { tone: 'worse', gaps: [1] },
        },
        rows: {},
      },
    )
    expect(w.findAll('.compared').map((line) => line.text())).toEqual([
      expect.stringMatching(/^Defense: 42 ?▼ 5/),
      expect.stringMatching(/^Fire Resist \+44% ?▼ 3/),
      expect.stringMatching(/^\+15 to Dexterity ?▼ 1/),
    ])
  })
})
