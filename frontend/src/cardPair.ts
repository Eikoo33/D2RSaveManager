import type { DescribedItem, ItemRecord } from './api'
import type { Key } from './i18n'
import { comparedValues, type ComparedValue } from './spareCopies'

/**
 * Two copies of an item, compared line by line on two cards side by side (`ComparedCards`):
 * - `ROW_SIDES`: the word, the tone and the order of both copies, the same in a row (`SpareValues`) and on the cards;
 * - `cardPair(copy, other, against)`: both cards, what differs on their lines, and the rows of the grid they share.
 * - `isPair(copy, other, against)`: whether these cards would tell the truth.
 * The cards are aligned by this grid alone: every part has its row, which stays empty on the card that lacks the part.
 */

/** what the copy of a row is compared with: the kept copy, at least as good, or the worn one, which it beats */
export type Against = 'kept' | 'worn'
/** first card, amber, or second one, green */
export type Tone = 'worse' | 'better'

interface RowSide {
  of: 'copy' | 'other'
  tone: Tone
  title: Key
  note?: Key
}
export const ROW_SIDES: Record<Against, [RowSide, RowSide]> = {
  kept: [
    { of: 'copy', tone: 'worse', title: 'spare.thisOne', note: 'spare.notAsGood' },
    { of: 'other', tone: 'better', title: 'spare.kept', note: 'spare.best' },
  ],
  worn: [
    { of: 'other', tone: 'worse', title: 'spare.worn' },
    { of: 'copy', tone: 'better', title: 'spare.thisOne', note: 'spare.isBetter' },
  ],
}

/** what differs on a line of a card */
export interface LineGap {
  tone: Tone
  /** distance to the other copy, one number per value of the line, 0 for a value that is the same */
  gaps: number[]
  /** the compared values, when the line also counts what the socketed items add */
  bare?: number[]
}

/** lines of a card, by part of `ItemTooltip`: `defense`, or the list of the line and its index (`properties-0`) */
export interface ComparedLines {
  /** the lines that differ from the other card */
  gaps: Record<string, LineGap>
  /** row of the grid for each line of a list; the other parts have a row of their name */
  rows: Record<string, string>
}

export interface CardSide extends Omit<RowSide, 'of'> {
  record: ItemRecord
  lines: ComparedLines
}
export interface CardPair {
  sides: CardSide[]
  /** `grid-template-rows` of both cards, with the name of each row; the page gives `--band` and `--block-gap` */
  rows: string
}

/** the notes of two copies with the same values, by their usual note */
const SAME_NOTES: Partial<Record<Key, Key>> = {
  'spare.notAsGood': 'spare.same',
  'spare.best': 'spare.sameValues',
}

/** whether the backend compares the item: none of its rolls is missing nor out of its range */
const isComparable = ({ item }: ItemRecord) =>
  (item.rolls ?? []).every(({ place, value, inRange }) => place === 'sockets' || (value !== null && inRange))

/**
 * Whether the bands of the pair are still right after a change of the saves. The copy to compare with is at least as
 * good (`kept`), or it is worn and the copy of the row beats it (`worn`). A higher value is always the better one.
 */
export function isPair(copy: ItemRecord, other: ItemRecord, against: Against): boolean {
  if (![copy, other].every(isComparable)) return false
  const [worse, better] = ROW_SIDES[against].map(({ of }) =>
    comparedValues({ copy, other }[of]).map(({ value }) => value),
  )
  if (worse.length !== better.length || better.some((value, i) => value < worse[i])) return false
  return (
    against === 'kept' ||
    (['equipped', 'mercenary'].includes(other.location) && better.some((value, i) => value > worse[i]))
  )
}

const partOf = ({ place, line }: Pick<ComparedValue, 'place' | 'line'>) =>
  place === 'defense' ? place : `${place}-${line}`

/** the lines of `own` that differ from `others`: both have the same values, in the same order */
function gapsOf(own: ComparedValue[], others: ComparedValue[], tone: Tone): Record<string, LineGap> {
  const lines: Record<string, LineGap> = {}
  own.forEach((compared, i) => {
    const { place, line, value, bare } = compared
    // no line of the card shows it
    if (place !== 'defense' && line === undefined) return
    const gap = (lines[partOf(compared)] ??= { tone, gaps: [] })
    gap.gaps.push(Math.abs(value - others[i].value))
    if (bare) (gap.bare ??= []).push(value)
  })
  return Object.fromEntries(Object.entries(lines).filter(([, { gaps }]) => gaps.some(Boolean)))
}

const LISTS = ['properties', 'setBonuses', 'socketed'] as const
type List = (typeof LISTS)[number]

/**
 * What tells a line of a list from the others, the same on both copies: its first roll, or its text without its
 * numbers, which vary with the sockets and with the owner.
 */
function identities(item: DescribedItem, list: List): string[] {
  const lines = item[list].map((line) => (typeof line === 'string' ? line : line.name).replace(/[+-]?\d+/g, '#'))
  item.rolls?.forEach(({ place, line }, i) => {
    if (place === list && line !== undefined && !lines[line].startsWith('roll ')) lines[line] = `roll ${i}`
  })
  return lines
}

/**
 * Pairs the lines of two lists, in their order: as many pairs as possible, each line of a single copy alone. The lines
 * of the first copy come before those of the second one where nothing pairs them.
 */
function matched(one: string[], other: string[]): [number?, number?][] {
  /** the most pairs from these lines on */
  const best = (i: number, j: number): number => (table[i * (other.length + 1) + j] ??= count(i, j))
  const table: number[] = []
  const count = (i: number, j: number) => {
    if (i === one.length || j === other.length) return 0
    return one[i] === other[j] ? 1 + best(i + 1, j + 1) : Math.max(best(i + 1, j), best(i, j + 1))
  }
  const pairs: [number?, number?][] = []
  let [i, j] = [0, 0]
  while (i < one.length || j < other.length) {
    if (i < one.length && one[i] === other[j]) pairs.push([i++, j++])
    else if (i < one.length && best(i + 1, j) >= best(i, j + 1)) pairs.push([i++, undefined])
    else pairs.push([undefined, j++])
  }
  return pairs
}

/** the parts of `ItemTooltip` above its lists, in their order */
const HEAD = ['name', 'runes', 'base', 'meta']
const LINES = ['defense', 'durability', 'quantity', 'class', 'dexterity', 'strength', 'level', 'unidentified']
const auto = (names: string[]) => names.map((name) => `[${name}] auto`)
/** line that opens the text of a card, below its band and the four lines of its place */
const TEXT = ['[text picture] auto', ...auto(HEAD)]

/** rows of two folded cards: their band, and what `compact` leaves of the text */
export const FOLDED_ROWS = ['[band] var(--band) [place] 0px', ...TEXT, '[after-text]'].join(' ')

export function cardPair(copy: ItemRecord, other: ItemRecord, against: Against): CardPair {
  const [first, second] = ROW_SIDES[against].map(({ of, ...side }) => ({ ...side, record: { copy, other }[of] }))
  const items = [first.record.item, second.record.item]
  const values = [first, second].map(({ record }) => comparedValues(record))
  const gaps = [gapsOf(values[0], values[1], first.tone), gapsOf(values[1], values[0], second.tone)]
  const isSame = values[0].every(({ value }, i) => value === values[1][i].value)

  const rowsOf: Record<string, string>[] = [{}, {}]
  /** rows of a list of lines, under a gap and its title */
  const listRows = (list: List, gap: string, title: string[]) => {
    const pairs = matched(identities(items[0], list), identities(items[1], list))
    pairs.forEach((pair, row) =>
      pair.forEach((line, side) => {
        if (line !== undefined) rowsOf[side][`${list}-${line}`] = `${list}-${row}`
      }),
    )
    return pairs.length ? [gap, ...auto([...title, ...pairs.map((_, row) => `${list}-${row}`)])] : []
  }
  const rolls = Math.max(...items.map((item) => item.rolls?.length ?? 0))
  const rows = [
    '[band] var(--band) [place] repeat(4, auto)',
    ...TEXT,
    ...auto(LINES),
    ...listRows('properties', '6px', []),
    ...(items.some((item) => item.ethereal || item.sockets) ? ['6px', ...auto(['sockets'])] : []),
    ...listRows('setBonuses', '8px', ['set']),
    ...listRows('socketed', '8px', ['socketed']),
    '[after-text lists-gap] var(--block-gap) [lists] auto',
    ...(rolls ? [`[rolls-gap] var(--block-gap) [rolls] repeat(${rolls + 1}, auto)`] : []),
  ]
  return {
    sides: [first, second].map((side, i) => ({
      ...side,
      note: (isSame && side.note && SAME_NOTES[side.note]) || side.note,
      lines: { gaps: gaps[i], rows: rowsOf[i] },
    })),
    rows: rows.join(' '),
  }
}
