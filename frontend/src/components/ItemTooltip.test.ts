import { mount } from '@vue/test-utils'
import { beforeEach, describe, expect, it } from 'vitest'
import type { DescribedItem, FavouriteList, ItemRecord, Status } from '../api'
import { favourites } from '../favourites'
import { itemTypeIcon } from '../itemTypeIcons'
import { store } from '../store'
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

/** liste de favoris dont chaque objet a un exemplaire, d'id donné */
const list = (name: string, ...ids: string[]): FavouriteList =>
  ({ name, entries: ids.map((id) => ({ id: `g${id}`, copies: [{ id } as ItemRecord] })) }) as FavouriteList

/** textes des lignes ordinaires de la fiche */
const lines = (w: ReturnType<typeof tip>) => w.findAll('.line').map((l) => [l.text(), l.classes()])

beforeEach(() => {
  // l'interface en français, les objets en anglais : la fiche suit la langue des objets
  store.status = { language: 'fr', itemLanguage: 'en' } as Status
  favourites.lists = []
})

describe("fiche d'un objet", () => {
  it("montre l'image réelle à l'échelle de sa taille d'inventaire, 28 px par case", () => {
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

  it("dessine le pictogramme de la catégorie sur une case et demie quand l'objet n'a pas d'image", () => {
    const ring = item({ code: 'zzz', category: 'ring' })
    const icon = itemTypeIcon('zzz', 'ring')
    const w = tip(ring)
    expect(w.get('.picture').attributes('style')).toBe('width: 42px; height: 42px;')
    expect(w.find('.picture img').exists()).toBe(false)
    expect(w.findAll('.picture svg path').map((p) => p.attributes('d'))).toEqual(icon.kind === 'svg' ? icon.paths : [])
  })

  it('affiche le nom dans la couleur de la qualité, la base dans la même couleur, et la qualité et le type', () => {
    const w = tip(item())
    expect(w.get('.name').text()).toBe('Bloodletter')
    expect(w.get('.name').classes()).toEqual(['name', 'q-unique'])
    expect(w.get('.base').text()).toBe('Gladius')
    expect(w.get('.base').classes()).toEqual(['base', 'q-unique'])
    expect(w.get('.meta').text()).toBe('Unique · Sword')
  })

  it("ajoute le rang de la base et le niveau de l'objet, dans la langue des objets", () => {
    expect(tip(item({ tier: 'exceptional', itemLevel: 85 })).get('.meta').text()).toBe(
      'Unique · Sword · Exceptional · iLvl 85',
    )
    store.status = { language: 'en', itemLanguage: 'fr' } as Status
    expect(tip(item({ tier: 'elite' })).get('.meta').text()).toBe('Unique · Sword · Élite')
  })

  it("n'affiche pas la base quand elle porte le nom de l'objet", () => {
    expect(tip(item({ name: 'Gladius', quality: 'normal' })).find('.base').exists()).toBe(false)
  })

  it("grise la base d'un objet normal", () => {
    const w = tip(item({ name: 'Superior Gladius', quality: 'normal' }))
    expect(w.get('.base').classes()).toEqual(['base', 'q-inferior'])
  })

  it("montre les runes d'un mot runique dans l'ordre, en image, ou par leur nom sans image", () => {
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

  it("ne montre pas de runes pour un objet serti qui n'est pas un mot runique", () => {
    expect(tip(item({ sockets: 1, socketed: [rune('r07', 'Tal Rune')] })).find('.runes').exists()).toBe(false)
  })

  it('liste défense, durabilité, quantité, niveau requis et objet non identifié', () => {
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

  it("n'affiche aucune de ces lignes quand elles ne s'appliquent pas", () => {
    expect(lines(tip(item({ maxDurability: 0, levelReq: 0, strengthReq: 0, dexterityReq: 0 })))).toEqual([])
  })

  it("montre les exigences dans l'ordre du jeu : classe, dextérité, force, puis niveau", () => {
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

  it('dessine en rouge chaque exigence que le porteur ne remplit pas, et elle seule', () => {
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

  it('ne vérifie jamais la classe d’un porteur sans classe (mercenaire)', () => {
    const req = item({ levelReq: 30, requiredClass: { id: 2, name: 'Necromancer' } })
    const merc = { level: 29, strength: 0, dexterity: 0, classId: null }
    expect(lines(tip(req, merc))).toEqual([
      ['(Necromancer Only)', ['line']],
      ['Required Level: 30', ['line', 'unmet']],
    ])
  })

  it('liste les propriétés, puis les bonus de set', () => {
    const w = tip(item({ properties: ['+20% Enhanced Damage', '+10 to Life'], setBonuses: ['+50 to Mana (2 Items)'] }))
    expect(w.findAll('.props > div').map((d) => d.text())).toEqual(['+20% Enhanced Damage', '+10 to Life'])
    expect(w.get('.set .set-title').text()).toBe('Set bonuses')
    expect(w.findAll('.set > div:not(.set-title)').map((d) => d.text())).toEqual(['+50 to Mana (2 Items)'])
    expect(tip(item()).find('.props').exists()).toBe(false)
    expect(tip(item()).find('.set').exists()).toBe(false)
  })

  it('indique un objet éthéré, serti, ou les deux', () => {
    const state = (over: Partial<DescribedItem>) => tip(item(over)).get('.props').text()
    expect(state({ ethereal: true, sockets: 4 })).toBe('Ethereal (Cannot be Repaired), Socketed (4)')
    expect(state({ ethereal: true })).toBe('Ethereal (Cannot be Repaired)')
    expect(state({ sockets: 3 })).toBe('Socketed (3)')
  })

  it('détaille les objets sertis, avec leur qualité et leurs propriétés quand ils en ont', () => {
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
    expect(sockets.map((s) => s.get('span').classes())).toEqual([['q-unique'], ['q-normal']])
    expect(sockets[1].find('.faint').exists()).toBe(false)
    expect(tip(item()).find('.sockets').exists()).toBe(false)
  })

  it("nomme en dernier, dans la langue des objets, les listes de favoris où est l'objet lu, sous une ★ dorée", () => {
    favourites.lists = [list('Runes', 'a'), list('Sorc', 'b', 'a'), list('Vide')]
    const socketed = item({ sockets: 1, socketed: [rune('r07', 'Tal Rune')] })
    const w = mount(ItemTooltip, { props: { item: socketed, itemId: 'a' } })
    const line = w.get('.favourite-lists')
    expect(line.text()).toBe('★ In: Runes, Sorc')
    expect(line.get('.star').text()).toBe('★')
    expect(w.get('.tooltip').element.lastElementChild).toBe(line.element)
    store.status = { language: 'en', itemLanguage: 'fr' } as Status
    expect(mount(ItemTooltip, { props: { item: item(), itemId: 'b' } }).get('.favourite-lists').text()).toBe(
      '★ Dans : Sorc',
    )
  })

  it("n'a pas de ligne des favoris pour un objet dans aucune liste ou sans id", () => {
    favourites.lists = [list('Runes', 'a')]
    expect(mount(ItemTooltip, { props: { item: item(), itemId: 'z' } }).find('.favourite-lists').exists()).toBe(false)
    expect(tip(item()).find('.favourite-lists').exists()).toBe(false)
  })
})
