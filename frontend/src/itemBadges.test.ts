/** @module-tag unit */
import { beforeEach, describe, expect, it } from 'vitest'
import type { DescribedItem, ItemStatBadge, Status } from './api'
import { CLASS_COLOR, CLASS_IMAGE } from './classIcons'
import { itemBadges } from './itemBadges'
import { store } from './store'

function item(over: Partial<DescribedItem> = {}): DescribedItem {
  return { code: 'cm1', ethereal: false, sockets: 0, socketed: [], properties: [], ...over } as DescribedItem
}

/** what each badge shows: key, text, tooltip */
const shown = (it: DescribedItem) => itemBadges(it).map((b) => [b.key, b.text, b.title])

/** a badge sent by the backend for the property of index `property` */
const stat = (s: ItemStatBadge['stat'], property: number, value: number, more: Partial<ItemStatBadge> = {}) =>
  ({ stat: s, property, value, ...more }) as ItemStatBadge

/** drawings of the icons of the statistics */
const PATHS: Record<string, string[]> = {
  'res-fire': [
    'M8 14.5 c-3 0 -4.5 -2 -4.5 -4.5 c0 -2.5 2 -3.5 2.5 -6 c1 1 1.5 2 1.5 3 c0.8 -0.6 1.3 -1.8 1.2 -3.5 c2 1.5 3.8 4 3.8 6.5 c0 2.5 -1.5 4.5 -4.5 4.5 Z',
  ],
  'res-cold': [
    'M8 1.5 V14.5 M2.4 4.75 L13.6 11.25 M2.4 11.25 L13.6 4.75',
    'M6.5 2.5 L8 4 L9.5 2.5 M6.5 13.5 L8 12 L9.5 13.5',
  ],
  'res-lightning': ['M9.5 1.5 L4 9 H7.5 L6.5 14.5 L12 7 H8.5 Z'],
  'res-poison': ['M8 2 C8 2 3.5 7 3.5 10 a4.5 4.5 0 0 0 9 0 C12.5 7 8 2 8 2 Z', 'M6.3 10.5 a1.2 1.2 0 1 0 0.01 0'],
  'res-all': [
    'M8 8 L8 2 A6 6 0 0 1 14 8 Z',
    'M8 8 L14 8 A6 6 0 0 1 8 14 Z',
    'M8 8 L8 14 A6 6 0 0 1 2 8 Z',
    'M8 8 L2 8 A6 6 0 0 1 8 2 Z',
    'M8 2 a6 6 0 1 1 0 12 a6 6 0 1 1 0 -12 Z',
  ],
  mindmg: [
    'M13.5 2.5 L7 9 M13.5 2.5 H11 M13.5 2.5 V5',
    'M4.5 7.5 L8.5 11.5',
    'M6.5 9.5 L2.5 13.5',
    'M3 1.5 V6.5 M1.2 4.7 L3 6.5 L4.8 4.7',
  ],
  maxdmg: [
    'M13.5 2.5 L7 9 M13.5 2.5 H11 M13.5 2.5 V5',
    'M4.5 7.5 L8.5 11.5',
    'M6.5 9.5 L2.5 13.5',
    'M3 6.5 V1.5 M1.2 3.3 L3 1.5 L4.8 3.3',
  ],
  ed: [
    'M13.5 2.5 L7 9 M13.5 2.5 H11 M13.5 2.5 V5',
    'M4.5 7.5 L8.5 11.5',
    'M6.5 9.5 L2.5 13.5',
    'M2.5 2.5 L9 9 M2.5 2.5 H5 M2.5 2.5 V5',
    'M11.5 7.5 L7.5 11.5',
    'M9.5 9.5 L13.5 13.5',
  ],
  ias: [
    'M13.5 2.5 L7 9 M13.5 2.5 H11 M13.5 2.5 V5',
    'M4.5 7.5 L8.5 11.5',
    'M6.5 9.5 L2.5 13.5',
    'M1 2.5 H5 M1 5 H3.5 M1 7.5 H2.5',
  ],
  fcr: ['M2.5 13.5 L10 6', 'M12 1.5 V5.5 M10 3.5 H14', 'M13.5 8 h0.01 M8 2 h0.01'],
  life: ['M3.5 10 a4.5 4.5 0 0 0 9 0 Z', 'M6.5 2 H9.5 M7 2 V5.5 a4.5 4.5 0 1 0 2 0 V2'],
  mana: ['M3.5 10 a4.5 4.5 0 0 0 9 0 Z', 'M6.5 2 H9.5 M7 2 V5.5 a4.5 4.5 0 1 0 2 0 V2'],
  manakill: [
    'M3.5 8 a4.5 4.5 0 1 1 9 0 V10.5 H10.5 V13 H5.5 V10.5 H3.5 Z',
    'M6.2 7.5 h0.01 M9.8 7.5 h0.01',
    'M7 13 V11 M9 13 V11',
  ],
  lifeleech: [
    'M8 1.5 C8 1.5 3.5 6.5 3.5 9.5 a4.5 4.5 0 0 0 9 0 C12.5 6.5 8 1.5 8 1.5 Z',
    'M5.8 9 L6.8 11.5 L7.8 9 M8.2 9 L9.2 11.5 L10.2 9',
  ],
  manaleech: [
    'M8 1.5 C8 1.5 3.5 6.5 3.5 9.5 a4.5 4.5 0 0 0 9 0 C12.5 6.5 8 1.5 8 1.5 Z',
    'M5.8 9 L6.8 11.5 L7.8 9 M8.2 9 L9.2 11.5 L10.2 9',
  ],
  frw: ['M7.5 2.5 V9 L12 10.5 c1.2 0.4 1.8 1.2 1.8 2.5 V13.5 H7.5 Z', 'M1.5 6 H5 M1 9 H5 M2 12 H5.5'],
  poison: [
    'M13.5 2.5 L7 9 M13.5 2.5 H11 M13.5 2.5 V5',
    'M4.5 7.5 L8.5 11.5',
    'M6.5 9.5 L2.5 13.5',
    'M12 9.2 c0 0 -1.9 2.3 -1.9 3.5 a1.9 1.9 0 0 0 3.8 0 c0 -1.2 -1.9 -3.5 -1.9 -3.5 Z',
  ],
  fhr: ['M13 8 a5 5 0 1 1 -1.5 -3.6', 'M11.8 1.6 V4.6 H14.8', 'M8.6 4.8 L6.8 8.2 H9.2 L7.4 11.4'],
  gold: ['M3 5 a5 2 0 1 0 10 0 a5 2 0 1 0 -10 0 Z', 'M3 5 V8 a5 2 0 0 0 10 0 V5', 'M3 8 V11 a5 2 0 0 0 10 0 V8'],
  mf: ['M7 1.5 L8.4 5.6 L12.5 7 L8.4 8.4 L7 12.5 L5.6 8.4 L1.5 7 L5.6 5.6 Z', 'M12.5 10.5 V14.5 M10.5 12.5 H14.5'],
}

/** the badges describe the item: the interface is always in the other language, which must not show */
function itemsIn(itemLanguage: 'en' | 'fr') {
  store.status = { language: itemLanguage === 'en' ? 'fr' : 'en', itemLanguage } as Status
}

beforeEach(() => itemsIn('en'))

describe('ethereal item and sockets', () => {
  it('shows nothing for an item without badge, even if a property looks like a statistic', () => {
    expect(itemBadges(item({ properties: ['+20% Enhanced Damage', 'Fire Resist +11%'] }))).toEqual([])
  })

  it('shows the ethereal state and the number of sockets, in the language of the items', () => {
    const sock = item({ code: 'hax', ethereal: true, sockets: 3, socketed: [item(), item()] })
    expect(shown(sock)).toEqual([
      ['ethereal', undefined, 'Ethereal'],
      ['sockets', '3', '3 sockets (2 filled)'],
    ])
    itemsIn('fr')
    expect(shown(sock)).toEqual([
      ['ethereal', undefined, 'Éthéré'],
      ['sockets', '3', '3 châsses (2 remplies)'],
    ])
  })

  it('writes "remplie" in the singular when a single socket is filled', () => {
    itemsIn('fr')
    expect(shown(item({ code: 'hax', sockets: 4, socketed: [item()] }))).toEqual([
      ['sockets', '4', '4 châsses (1 remplie)'],
    ])
  })

  it('writes "socket" in the singular when the item has only one', () => {
    const one = item({ code: 'rin', sockets: 1, socketed: [item()] })
    expect(shown(one)).toEqual([['sockets', '1', '1 socket (1 filled)']])
    itemsIn('fr')
    expect(shown(one)).toEqual([['sockets', '1', '1 châsse (1 remplie)']])
  })

  it('writes "remplie" in the singular for 0 in French too, not in English', () => {
    const empty = item({ code: 'hax', sockets: 4, socketed: [] })
    expect(shown(empty)).toEqual([['sockets', '4', '4 sockets (0 filled)']])
    itemsIn('fr')
    expect(shown(empty)).toEqual([['sockets', '4', '4 châsses (0 remplie)']])
  })
})

describe('same language for the interface and the items', () => {
  it.each([
    ['en', 'Ethereal', 'sockets', '2 sockets (1 filled)'],
    ['fr', 'Éthéré', 'châsses', '2 châsses (1 remplie)'],
  ] as const)('writes every badge in it: %s', (language, ethereal, sockets, title) => {
    store.status = { language, itemLanguage: language } as Status
    const sock = item({ ethereal: true, sockets: 2, socketed: [item()] })
    expect(itemBadges(sock).map((b) => [b.words, b.title])).toEqual([
      [ethereal, ethereal],
      [sockets, title],
    ])
  })
})

describe('words of the ethereal state and of the sockets', () => {
  const written = (it: DescribedItem) => itemBadges(it).map((b) => b.words)

  it('names the ethereal state and the sockets in the language of the items', () => {
    const sock = item({ code: 'hax', ethereal: true, sockets: 3 })
    expect(written(sock)).toEqual(['Ethereal', 'sockets'])
    itemsIn('fr')
    expect(written(sock)).toEqual(['Éthéré', 'châsses'])
  })

  it('writes a single socket in the singular', () => {
    const one = item({ code: 'hax', sockets: 1 })
    expect(written(one)).toEqual(['socket'])
    itemsIn('fr')
    expect(written(one)).toEqual(['châsse'])
  })
})

describe('statistics sent by the backend', () => {
  // properties in a language the front end does not know: only the badge of the backend counts
  const properties = [
    'Feuerwiderstand +11%',
    'Kältewiderstand +12%',
    'Blitzwiderstand +13%',
    'Giftwiderstand +14%',
    'Alle Widerstände +15',
    '+3 Minimalschaden',
    '+10 Maximalschaden',
    '+30% Erhöhter Schaden',
    '+15% Erhöhte Angriffsgeschwindigkeit',
    '+10% Schnellere Zauberrate',
    '+20 Leben',
    '+17 Mana',
    '+1 Mana nach jedem Tötungserfolg',
    '3% Leben pro Treffer gestohlen',
    '2% Mana pro Treffer gestohlen',
    '+5% Schnelleres Rennen/Gehen',
    '+51 Giftschaden über 3 Sekunden',
    '+8% Schnellere Erholung nach Treffer',
    '10% Extra-Gold von Monstern',
    '7% Bessere Chance, magische Gegenstände zu finden',
  ]
  const charm = item({
    properties,
    badges: [
      stat('fireResist', 0, 11),
      stat('coldResist', 1, 12),
      stat('lightningResist', 2, 13),
      stat('poisonResist', 3, 14),
      stat('allResist', 4, 15),
      stat('minDamage', 5, 3),
      stat('maxDamage', 6, 10),
      stat('enhancedDamage', 7, 30),
      stat('attackSpeed', 8, 15),
      stat('castRate', 9, 10),
      stat('life', 10, 20),
      stat('mana', 11, 17),
      stat('manaPerKill', 12, 1),
      stat('lifeLeech', 13, 3),
      stat('manaLeech', 14, 2),
      stat('runSpeed', 15, 5),
      stat('poisonDamage', 16, 51),
      stat('hitRecovery', 17, 8),
      stat('goldFind', 18, 10),
      stat('magicFind', 19, 7),
    ],
  })

  it('gives each statistic its key and its formatted number, with its line as a tooltip', () => {
    expect(shown(charm)).toEqual(
      [
        ['res-fire', '11%'],
        ['res-cold', '12%'],
        ['res-lightning', '13%'],
        ['res-poison', '14%'],
        ['res-all', '15%'],
        ['mindmg', '+3'],
        ['maxdmg', '+10'],
        ['ed', '30%'],
        ['ias', '15%'],
        ['fcr', '10%'],
        ['life', '+20'],
        ['mana', '+17'],
        ['manakill', '+1'],
        ['lifeleech', '3%'],
        ['manaleech', '2%'],
        ['frw', '5%'],
        ['poison', '+51'],
        ['fhr', '8%'],
        ['gold', '10%'],
        ['mf', '7%'],
      ].map(([key, text], i) => [key, text, properties[i]]),
    )
  })

  it('keeps the tint, the fills and the drawing of each statistic', () => {
    expect(itemBadges(charm).map((b) => [b.key, b.color, b.fills ?? null])).toEqual([
      ['res-fire', '#ff7a45', null],
      ['res-cold', '#7cc7ff', null],
      ['res-lightning', '#ffd84a', null],
      ['res-poison', '#7fdc5c', null],
      ['res-all', '#e8d8b0', ['#ff7a45', '#7cc7ff', '#ffd84a', '#7fdc5c']],
      ['mindmg', '#c8d2dc', null],
      ['maxdmg', '#e6dcc8', null],
      ['ed', '#ff8a5a', null],
      ['ias', '#ffd080', null],
      ['fcr', '#c58cff', null],
      ['life', '#ff5a5a', ['#ff5a5a']],
      ['mana', '#5a8cff', ['#5a8cff']],
      ['manakill', '#5a8cff', null],
      ['lifeleech', '#ff5a5a', null],
      ['manaleech', '#5a8cff', null],
      ['frw', '#c8e6a0', null],
      ['poison', '#7ed957', ['', '', '', '#7ed957']],
      ['fhr', '#ffb070', null],
      ['gold', '#e8c050', ['#e8c050']],
      ['mf', '#8c8cff', ['#8c8cff']],
    ])
    expect(Object.fromEntries(itemBadges(charm).map((b) => [b.key, b.paths]))).toEqual(PATHS)
  })

  it('says each statistic in short words, in the language of the items', () => {
    const words = [
      ['res-fire', 'fire resist', 'rés. feu'],
      ['res-cold', 'cold resist', 'rés. froid'],
      ['res-lightning', 'lightning resist', 'rés. foudre'],
      ['res-poison', 'poison resist', 'rés. poison'],
      ['res-all', 'all resist', 'toutes rés.'],
      ['mindmg', 'min damage', 'dégâts min.'],
      ['maxdmg', 'max damage', 'dégâts max.'],
      ['ed', 'enhanced damage', 'dégâts améliorés'],
      ['ias', 'faster attack', "vitesse d'attaque"],
      ['fcr', 'faster cast', 'vitesse de sort'],
      ['life', 'life', 'vie'],
      ['mana', 'mana', 'mana'],
      ['manakill', 'mana per kill', 'mana par victime'],
      ['lifeleech', 'life leech', 'vol de vie'],
      ['manaleech', 'mana leech', 'vol de mana'],
      ['frw', 'faster run/walk', 'marche/course'],
      ['poison', 'poison damage', 'dégâts de poison'],
      ['fhr', 'faster recovery', 'récupération'],
      ['gold', 'gold find', "découverte d'or"],
      ['mf', 'magic find', 'découverte magique'],
    ]
    const written = () => itemBadges(charm).map((b) => [b.key, b.words])
    expect(written()).toEqual(words.map(([key, en]) => [key, en]))
    itemsIn('fr')
    expect(written()).toEqual(words.map(([key, , fr]) => [key, fr]))
  })

  it('shows the total poison damage, or its range', () => {
    const text = (badge: ItemStatBadge) => itemBadges(item({ properties: ['x'], badges: [badge] }))[0].text
    expect(text(stat('poisonDamage', 0, 51))).toBe('+51')
    expect(text(stat('poisonDamage', 0, 10, { max: 20 }))).toBe('10-20')
  })
})

describe('skills of the grand charms', () => {
  it('replaces the class by its icon and its colour, with the whole line as a tooltip', () => {
    const [badge] = itemBadges(
      item({
        code: 'cm3',
        properties: ['+15 to Life', '+1 to Fire Skills (Sorceress Only)'],
        badges: [stat('skillTab', 1, 1, { classId: 1, text: '+1 to Fire Skills' })],
      }),
    )
    expect(badge.key).toBe('skilltab')
    expect(badge.text).toBe('+1 to Fire Skills')
    expect(badge.title).toBe('+1 to Fire Skills (Sorceress Only)')
    expect(badge.color).toBe('#6fa8ff')
    expect(badge.image).toBe(CLASS_IMAGE[1])
    expect(badge.image?.endsWith('/sorceress.webp')).toBe(true)
    expect(badge.paths).toEqual([])
    // its text is already in words
    expect(badge.words).toBeUndefined()
  })

  it('takes the colour of the class sent, whatever the language of the item', () => {
    const [badge] = itemBadges(
      item({
        properties: ['+1 Fluch-Fertigkeiten (Nur Totenbeschwörer)'],
        badges: [stat('skillTab', 0, 1, { classId: 2, text: '+1 Fluch-Fertigkeiten' })],
      }),
    )
    expect([badge.key, badge.text, badge.color]).toEqual(['skilltab', '+1 Fluch-Fertigkeiten', CLASS_COLOR[2]])
  })

  it('keeps the whole line when the class has no known image', () => {
    const [badge] = itemBadges(
      item({
        properties: ['+1 to Odd Skills (Pirate Only)'],
        badges: [stat('skillTab', 0, 1, { classId: 9, text: '+1 to Odd Skills' })],
      }),
    )
    expect(badge).toMatchObject({
      key: 'skilltab',
      text: '+1 to Odd Skills (Pirate Only)',
      image: undefined,
      color: undefined,
    })
  })
})

describe('order of the icons', () => {
  it('keeps the order of the badges of the backend, then the ethereal state and the sockets', () => {
    const charm = item({
      code: 'cm3',
      ethereal: true,
      sockets: 1,
      properties: ['Fire Resist +5%', '+20 to Life', '+1 to Fire Skills (Sorceress Only)'],
      badges: [
        stat('fireResist', 0, 5),
        stat('life', 1, 20),
        stat('skillTab', 2, 1, { classId: 1, text: '+1 to Fire Skills' }),
      ],
    })
    expect(itemBadges(charm).map((b) => b.key)).toEqual(['res-fire', 'life', 'skilltab', 'ethereal', 'sockets'])
  })
})
