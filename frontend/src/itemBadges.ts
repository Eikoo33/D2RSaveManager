import type { BadgeStat, DescribedItem, ItemStatBadge } from './api'
import { tItem, tItemCount, type Key } from './i18n'
import { CLASS_COLOR, CLASS_IMAGE } from './classIcons'

/**
 * Status icons shown in the lists of items in place of the statistics.
 *
 * The backend chooses the statistics of an item that have an icon, and their order (`DescribedItem.badges`); this
 * module gives them their drawing (STAT_BADGES). The ethereal state and the sockets, decided here, follow.
 * Their texts describe the item: they are in the language of the items, like the lines of its properties.
 */
export interface ItemBadge {
  /** stable identifier (render key, CSS class `badge-<key>`) */
  key: string
  /** SVG paths (viewBox 0 0 16 16, stroke), drawn in order; empty = text alone */
  paths: string[]
  /** image shown in place of the paths (class icon, for example) */
  image?: string
  /** tint of the badge (#rrggbb): text, paths and border; for an image, its border alone */
  color?: string
  /** fill colours of the paths, in order (path without colour: stroke alone) */
  fills?: string[]
  /** short text shown next to the icon (a number, for example) */
  text?: string
  /** meaning of the badge in short words, after the text when the width allows it; absent when the text says it */
  words?: string
  /** tooltip, and text read by screen readers */
  title: string
}

/** a rule gives no badge, one or several */
type Rule = (item: DescribedItem) => ItemBadge | ItemBadge[] | null

/** ethereal item */
const ethereal: Rule = (item) =>
  item.ethereal
    ? {
        key: 'ethereal',
        // outline of a ghost
        paths: ['M4 14 V7 a4 4 0 0 1 8 0 V14 l-2 -1.5 -2 1.5 -2 -1.5 Z', 'M6.5 7.5 h0.01 M9.5 7.5 h0.01'],
        words: tItem('badge.ethereal'),
        title: tItem('badge.ethereal'),
      }
    : null

/** sockets: only when there are some, with their number */
const sockets: Rule = (item) =>
  item.sockets > 0
    ? {
        key: 'sockets',
        // hole of a socket
        paths: ['M8 2.5 a5.5 5.5 0 1 1 0 11 a5.5 5.5 0 1 1 0 -11 Z', 'M8 5.5 a2.5 2.5 0 1 1 0 5 a2.5 2.5 0 1 1 0 -5 Z'],
        text: String(item.sockets),
        words: tItemCount('badge.words.sockets', item.sockets),
        title: tItem('badge.sockets', {
          total: tItemCount('badge.socketCount', item.sockets, { n: item.sockets }),
          used: tItemCount('badge.socketsFilled', item.socketed.length, { n: item.socketed.length }),
        }),
      }
    : null

/** elemental resistances: icon and tint of each element */
const ELEMENTS = {
  fire: {
    color: '#ff7a45',
    // flame
    paths: ['M8 14.5 c-3 0 -4.5 -2 -4.5 -4.5 c0 -2.5 2 -3.5 2.5 -6 c1 1 1.5 2 1.5 3 c0.8 -0.6 1.3 -1.8 1.2 -3.5 c2 1.5 3.8 4 3.8 6.5 c0 2.5 -1.5 4.5 -4.5 4.5 Z'],
  },
  cold: {
    color: '#7cc7ff',
    // snowflake
    paths: ['M8 1.5 V14.5 M2.4 4.75 L13.6 11.25 M2.4 11.25 L13.6 4.75', 'M6.5 2.5 L8 4 L9.5 2.5 M6.5 13.5 L8 12 L9.5 13.5'],
  },
  lightning: {
    color: '#ffd84a',
    // lightning bolt
    paths: ['M9.5 1.5 L4 9 H7.5 L6.5 14.5 L12 7 H8.5 Z'],
  },
  poison: {
    color: '#7fdc5c',
    // drop and bubble
    paths: ['M8 2 C8 2 3.5 7 3.5 10 a4.5 4.5 0 0 0 9 0 C12.5 7 8 2 8 2 Z', 'M6.3 10.5 a1.2 1.2 0 1 0 0.01 0'],
  },
}

/** all resistances: circled disc of four quarters in the colours of the elements */
const ALL_RESIST = {
  color: '#e8d8b0',
  paths: [
    'M8 8 L8 2 A6 6 0 0 1 14 8 Z',
    'M8 8 L14 8 A6 6 0 0 1 8 14 Z',
    'M8 8 L8 14 A6 6 0 0 1 2 8 Z',
    'M8 8 L2 8 A6 6 0 0 1 8 2 Z',
    'M8 2 a6 6 0 1 1 0 12 a6 6 0 1 1 0 -12 Z',
  ],
  fills: [ELEMENTS.fire.color, ELEMENTS.cold.color, ELEMENTS.lightning.color, ELEMENTS.poison.color],
}

/** flask (outline and liquid filled with its colour), for life and mana */
const flask = (color: string) => ({
  color,
  paths: ['M3.5 10 a4.5 4.5 0 0 0 9 0 Z', 'M6.5 2 H9.5 M7 2 V5.5 a4.5 4.5 0 1 0 2 0 V2'],
  fills: [color],
})

/** life or mana leech: drop of its colour and fangs */
const leech = (color: string) => ({
  color,
  paths: ['M8 1.5 C8 1.5 3.5 6.5 3.5 9.5 a4.5 4.5 0 0 0 9 0 C12.5 6.5 8 1.5 8 1.5 Z', 'M5.8 9 L6.8 11.5 L7.8 9 M8.2 9 L9.2 11.5 L10.2 9'],
})

/** sword (blade, guard, grip), base of the icons of damage and attack speed */
const SWORD = ['M13.5 2.5 L7 9 M13.5 2.5 H11 M13.5 2.5 V5', 'M4.5 7.5 L8.5 11.5', 'M6.5 9.5 L2.5 13.5']

/** drawing of the icon of a statistic: tint, paths, fills */
interface Look {
  color: string
  paths: string[]
  fills?: string[]
}

/** a statistic sent by the backend becomes a badge; `title`: its line in the properties */
type Draw = (badge: ItemStatBadge, title: string) => ItemBadge

/** badge of a statistic: key, drawing, words and format of the number */
const icon =
  (key: string, look: Look, words: Key, text: (badge: ItemStatBadge) => string): Draw =>
  (badge, title) => ({
    key,
    paths: look.paths,
    fills: look.fills,
    color: look.color,
    text: text(badge),
    words: tItem(words),
    title,
  })

/** formats of the number: "+N" or "N%" */
const plus = (b: ItemStatBadge) => `+${b.value}`
const percent = (b: ItemStatBadge) => `${b.value}%`

/**
 * Skill tree of a grand charm ("+1 to Fire Skills (Sorceress Only)"): the class in parentheses is replaced by its
 * icon, before the text; without a known image, the whole line stays. The text is already in words.
 */
const skillTab: Draw = (badge, title) => {
  const image = CLASS_IMAGE[badge.classId!]
  return {
    key: 'skilltab',
    paths: [],
    image,
    color: CLASS_COLOR[badge.classId!],
    text: image ? badge.text : title,
    title,
  }
}

/** the drawing of each statistic (one per value of BadgeStat: vue-tsc refuses a missing one) */
const STAT_BADGES: Record<BadgeStat, Draw> = {
  fireResist: icon('res-fire', ELEMENTS.fire, 'badge.words.fireResist', percent),
  coldResist: icon('res-cold', ELEMENTS.cold, 'badge.words.coldResist', percent),
  lightningResist: icon('res-lightning', ELEMENTS.lightning, 'badge.words.lightningResist', percent),
  poisonResist: icon('res-poison', ELEMENTS.poison, 'badge.words.poisonResist', percent),
  allResist: icon('res-all', ALL_RESIST, 'badge.words.allResist', percent),
  minDamage: icon(
    'mindmg',
    // sword and downward arrow (minimum)
    { color: '#c8d2dc', paths: [...SWORD, 'M3 1.5 V6.5 M1.2 4.7 L3 6.5 L4.8 4.7'] },
    'badge.words.minDamage',
    plus,
  ),
  maxDamage: icon(
    'maxdmg',
    // sword and upward arrow (maximum)
    { color: '#e6dcc8', paths: [...SWORD, 'M3 6.5 V1.5 M1.2 3.3 L3 1.5 L4.8 3.3'] },
    'badge.words.maxDamage',
    plus,
  ),
  enhancedDamage: icon(
    'ed',
    {
      color: '#ff8a5a',
      // two crossed swords
      paths: [...SWORD, 'M2.5 2.5 L9 9 M2.5 2.5 H5 M2.5 2.5 V5', 'M11.5 7.5 L7.5 11.5', 'M9.5 9.5 L13.5 13.5'],
    },
    'badge.words.enhancedDamage',
    percent,
  ),
  attackSpeed: icon(
    'ias',
    // sword and speed lines
    { color: '#ffd080', paths: [...SWORD, 'M1 2.5 H5 M1 5 H3.5 M1 7.5 H2.5'] },
    'badge.words.attackSpeed',
    percent,
  ),
  castRate: icon(
    'fcr',
    // wand and sparks
    { color: '#c58cff', paths: ['M2.5 13.5 L10 6', 'M12 1.5 V5.5 M10 3.5 H14', 'M13.5 8 h0.01 M8 2 h0.01'] },
    'badge.words.castRate',
    percent,
  ),
  life: icon('life', flask('#ff5a5a'), 'badge.words.life', plus),
  mana: icon('mana', flask('#5a8cff'), 'badge.words.mana', plus),
  manaPerKill: icon(
    'manakill',
    {
      color: '#5a8cff',
      // skull (the victim)
      paths: [
        'M3.5 8 a4.5 4.5 0 1 1 9 0 V10.5 H10.5 V13 H5.5 V10.5 H3.5 Z',
        'M6.2 7.5 h0.01 M9.8 7.5 h0.01',
        'M7 13 V11 M9 13 V11',
      ],
    },
    'badge.words.manaPerKill',
    plus,
  ),
  lifeLeech: icon('lifeleech', leech('#ff5a5a'), 'badge.words.lifeLeech', percent),
  manaLeech: icon('manaleech', leech('#5a8cff'), 'badge.words.manaLeech', percent),
  runSpeed: icon(
    'frw',
    {
      color: '#c8e6a0',
      // boot and speed lines
      paths: ['M7.5 2.5 V9 L12 10.5 c1.2 0.4 1.8 1.2 1.8 2.5 V13.5 H7.5 Z', 'M1.5 6 H5 M1 9 H5 M2 12 H5.5'],
    },
    'badge.words.runSpeed',
    percent,
  ),
  poisonDamage: icon(
    'poison',
    {
      color: '#7ed957',
      // blade dripping a drop of poison
      paths: [
        ...SWORD,
        'M12 9.2 c0 0 -1.9 2.3 -1.9 3.5 a1.9 1.9 0 0 0 3.8 0 c0 -1.2 -1.9 -3.5 -1.9 -3.5 Z',
      ],
      fills: ['', '', '', '#7ed957'],
    },
    'badge.words.poisonDamage',
    // total damage over the duration; a range (min-max) is shown as it is
    (b) => (b.max === undefined ? plus(b) : `${b.value}-${b.max}`),
  ),
  hitRecovery: icon(
    'fhr',
    {
      color: '#ffb070',
      // circular arrow (recovery) around a lightning bolt (the hit taken)
      paths: ['M13 8 a5 5 0 1 1 -1.5 -3.6', 'M11.8 1.6 V4.6 H14.8', 'M8.6 4.8 L6.8 8.2 H9.2 L7.4 11.4'],
    },
    'badge.words.hitRecovery',
    percent,
  ),
  goldFind: icon(
    'gold',
    {
      color: '#e8c050',
      // pile of coins
      paths: [
        'M3 5 a5 2 0 1 0 10 0 a5 2 0 1 0 -10 0 Z',
        'M3 5 V8 a5 2 0 0 0 10 0 V5',
        'M3 8 V11 a5 2 0 0 0 10 0 V8',
      ],
      fills: ['#e8c050'],
    },
    'badge.words.goldFind',
    percent,
  ),
  magicFind: icon(
    'mf',
    {
      color: '#8c8cff',
      // twinkling star (magic items) and small spark
      paths: [
        'M7 1.5 L8.4 5.6 L12.5 7 L8.4 8.4 L7 12.5 L5.6 8.4 L1.5 7 L5.6 5.6 Z',
        'M12.5 10.5 V14.5 M10.5 12.5 H14.5',
      ],
      fills: ['#8c8cff'],
    },
    'badge.words.magicFind',
    percent,
  ),
  skillTab,
}

/** statistics chosen by the backend, in its order */
const stats: Rule = (item) =>
  (item.badges ?? []).map((badge) => STAT_BADGES[badge.stat](badge, item.properties[badge.property]))

const RULES: Rule[] = [stats, ethereal, sockets]

export function itemBadges(item: DescribedItem): ItemBadge[] {
  return RULES.flatMap((rule) => rule(item) ?? [])
}
