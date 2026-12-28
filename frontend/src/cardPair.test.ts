/** @module-tag unit */
import { beforeEach, describe, expect, it } from 'vitest'
import type { DescribedItem, ItemRecord, RolledValue, Status } from './api'
import { cardPair, FOLDED_ROWS, isPair } from './cardPair'
import { BEST_RING, copy, LOW_RING, OLD_CREST, STORED, WORN } from './spare.fixture'
import { store } from './store'

beforeEach(() => {
  store.status = { language: 'en', itemLanguage: 'en' } as Status
})

describe('the two cards of a pair', () => {
  const bands = (pair: ReturnType<typeof cardPair>) => pair.sides.map(({ title, note, tone }) => [title, note, tone])

  it('are the spare copy, then the kept one, which is the best', () => {
    const pair = cardPair(LOW_RING, BEST_RING, 'kept')
    expect(pair.sides.map(({ record }) => record)).toEqual([LOW_RING, BEST_RING])
    expect(bands(pair)).toEqual([
      ['spare.thisOne', 'spare.notAsGood', 'worse'],
      ['spare.kept', 'spare.best', 'better'],
    ])
  })

  it('are the worn copy, then the stored one, which is better', () => {
    const pair = cardPair(STORED, WORN, 'worn')
    expect(pair.sides.map(({ record }) => record)).toEqual([WORN, STORED])
    expect(bands(pair)).toEqual([
      ['spare.worn', undefined, 'worse'],
      ['spare.thisOne', 'spare.isBetter', 'better'],
    ])
  })

  it('say that two copies with the same values are the same, and mark no line', () => {
    const pair = cardPair(OLD_CREST, STORED, 'kept')
    expect(bands(pair)).toEqual([
      ['spare.thisOne', 'spare.same', 'worse'],
      ['spare.kept', 'spare.sameValues', 'better'],
    ])
    expect(pair.sides.map(({ lines }) => lines.gaps)).toEqual([{}, {}])
  })
})

/** two copies with these items, and what differs on the lines of each one */
const gapsOf = (one: Partial<DescribedItem>, other: Partial<DescribedItem>) =>
  cardPair(copy({}, one), copy({}, other), 'kept').sides.map(({ lines }) => lines.gaps)
const roll = (value: number, over: Partial<RolledValue> = {}): RolledValue => ({
  ...{ place: 'properties', line: 0, value, min: 0, max: 99, inRange: true },
  ...over,
})

describe('gaps of the lines of a pair', () => {
  it('are the ones of the defense and of the rolls that differ, by line of the card', () => {
    const boots = (defense: number, fire: number, bonus: number) => ({
      defense,
      properties: ['Indestructible', `Fire Resist +${fire}%`, '+50 to Life'],
      setBonuses: [`+${bonus} to Dexterity`],
      rolls: [roll(fire, { line: 1 }), roll(50, { line: 2 }), roll(bonus, { place: 'setBonuses' })],
    })
    expect(gapsOf(boots(42, 44, 10), boots(47, 47, 15))).toEqual([
      {
        defense: { tone: 'worse', gaps: [5] },
        'properties-1': { tone: 'worse', gaps: [3] },
        'setBonuses-0': { tone: 'worse', gaps: [5] },
      },
      {
        defense: { tone: 'better', gaps: [5] },
        'properties-1': { tone: 'better', gaps: [3] },
        'setBonuses-0': { tone: 'better', gaps: [5] },
      },
    ])
  })

  it('has one gap per roll on a line that shows two, 0 for the one that is the same', () => {
    const eye = (min: number, max: number) => ({
      defense: null,
      properties: [`Adds ${min}-${max} Cold Damage`],
      rolls: [roll(min), roll(max)],
    })
    expect(gapsOf(eye(1, 4), eye(1, 5))[0]).toEqual({ 'properties-0': { tone: 'worse', gaps: [0, 1] } })
    expect(gapsOf(eye(1, 4), eye(1, 4))[0]).toEqual({})
  })

  it('gives the values without the sockets when the line counts what they add', () => {
    const jewel = copy({}).item
    const visage = (shown: number, value: number, over: Partial<DescribedItem> = {}) => ({
      ...{ defense: null, properties: [`+${shown} to Strength`], rolls: [roll(value)] },
      ...over,
    })
    const [worn, best] = gapsOf(visage(35, 26, { socketed: [jewel] }), visage(30, 30))
    expect(worn).toEqual({ 'properties-0': { tone: 'worse', gaps: [4], bare: [26] } })
    expect(best).toEqual({ 'properties-0': { tone: 'better', gaps: [4] } })
  })

  it('leaves out a roll that no line of the card shows', () => {
    const hidden = (value: number) => ({ defense: null, rolls: [roll(value, { line: undefined, text: 'Hidden' })] })
    expect(gapsOf(hidden(1), hidden(2))).toEqual([{}, {}])
  })
})

/** row of each line of these lists, by copy */
const rowsOf = (one: Partial<DescribedItem>, other: Partial<DescribedItem>) =>
  cardPair(copy({}, one), copy({}, other), 'kept').sides.map(({ lines }) => lines.rows)

describe('rows of the lines of a pair', () => {
  it('are the same for the lines that only differ by their numbers', () => {
    const [one, other] = rowsOf(
      { properties: ['+1 to Life', '-5% Poison'] },
      { properties: ['+9 to Life', '+7% Poison'] },
    )
    expect(one).toEqual({ 'properties-0': 'properties-0', 'properties-1': 'properties-1' })
    expect(other).toEqual(one)
  })

  it('leave a row free on the copy that lacks a line, without shifting the next ones', () => {
    const [one, other] = rowsOf(
      { properties: ['Indestructible', '+1 to Life', '+2 to Mana'] },
      { properties: ['Indestructible', '10% Magic Find', '+5 to Life', '+2 to Mana', 'Cannot Be Frozen'] },
    )
    expect(Object.values(one)).toEqual(['properties-0', 'properties-2', 'properties-3'])
    expect(Object.values(other)).toEqual([0, 1, 2, 3, 4].map((row) => `properties-${row}`))
  })

  it('put a line of one copy above the line of the other when both have nothing in common', () => {
    const [one, other] = rowsOf({ properties: ['+1 to Fire Ball'] }, { properties: ['+3 to Ice Bolt'] })
    expect([Object.values(one), Object.values(other)]).toEqual([['properties-0'], ['properties-1']])
  })

  it('join the lines of the same roll, whatever their text', () => {
    const [one, other] = rowsOf(
      { properties: ['Adds 5 Damage'], rolls: [roll(5)] },
      { properties: ['+1 to Life', 'Adds 5-9 Cold Damage'], rolls: [roll(9, { line: 1 })] },
    )
    expect([Object.values(one), Object.values(other)]).toEqual([['properties-1'], ['properties-0', 'properties-1']])
  })

  it('match the set bonuses and the socketed items too', () => {
    const named = (name: string) => ({ ...copy({}).item, name })
    const [one, other] = rowsOf(
      { setBonuses: ['+5 to Life'], socketed: [named('Ral'), named('Um')] },
      { setBonuses: ['+5 to Mana', '+5 to Life'], socketed: [named('Um')] },
    )
    expect(one).toEqual({ 'setBonuses-0': 'setBonuses-1', 'socketed-0': 'socketed-0', 'socketed-1': 'socketed-1' })
    expect(other).toEqual({
      ...{ 'setBonuses-0': 'setBonuses-0', 'setBonuses-1': 'setBonuses-1' },
      ...{ 'socketed-0': 'socketed-1' },
    })
  })
})

describe('shared rows of the grid of a pair', () => {
  const gridOf = (one: Partial<DescribedItem>, other: Partial<DescribedItem>) =>
    cardPair(copy({}, one), copy({}, other), 'kept').rows

  it('go from the band to the rolls, each line of the cards having its own', () => {
    const ring = (value: number, stat: string) => ({ properties: [`+${value} to ${stat}`], rolls: [roll(value)] })
    expect(gridOf(ring(1, 'Life'), ring(2, 'Mana'))).toBe(
      '[band] var(--band) [place] repeat(4, auto) [text picture] auto [name] auto [runes] auto [base] auto ' +
        '[meta] auto [defense] auto [durability] auto [quantity] auto [class] auto [dexterity] auto [strength] auto [level] auto ' +
        '[unidentified] auto 6px [properties-0] auto [after-text lists-gap] var(--block-gap) [lists] auto ' +
        '[rolls-gap] var(--block-gap) [rolls] repeat(2, auto)',
    )
  })

  it('keep a gap above each part that a copy has, and none for the rolls of an item without any', () => {
    const jewel = copy({}).item
    const rows = gridOf({ setBonuses: ['+1 to Life'], sockets: 1, socketed: [jewel] }, { ethereal: true })
    expect(rows).toContain(
      '[unidentified] auto 6px [sockets] auto 8px [set] auto [setBonuses-0] auto 8px [socketed] auto [socketed-0] auto',
    )
    expect(rows).toMatch(/\[lists\] auto$/)
  })

  it('are the band and what tells the item once folded, the text still starting where its place would', () => {
    expect(FOLDED_ROWS).toBe(
      '[band] var(--band) [place] 0px [text picture] auto [name] auto [runes] auto [base] auto [meta] auto [after-text]',
    )
  })

  // CSS reads "text" as "text-end" where a part ends
  it('have no name that CSS reads in another way', () => {
    expect(gridOf({}, {})).not.toMatch(/-(start|end)\b/)
  })
})

describe('pair that is still true', () => {
  const crest = (defense: number, over: Partial<ItemRecord> = {}) => copy({ location: 'stash', ...over }, { defense })
  const ring = (...rolls: Partial<RolledValue>[]) => copy({}, { defense: null, rolls: rolls.map((r) => roll(5, r)) })
  const worn = { location: 'equipped' }

  it.each([
    ['a kept copy that is better', crest(100), crest(120), 'kept', true],
    ['a kept copy with the same values', crest(100), crest(100), 'kept', true],
    ['a kept copy that is worse', crest(120), crest(100), 'kept', false],
    ['a kept copy that is worse on one roll', ring({ value: 1 }, { value: 9 }), ring({ value: 2 }, {}), 'kept', false],
    ['a worn copy that is worse', crest(120), crest(100, worn), 'worn', true],
    ['a copy worn by a mercenary', crest(120), crest(100, { location: 'mercenary' }), 'worn', true],
    ['a worn copy with the same values', crest(100), crest(100, worn), 'worn', false],
    ['a worn copy that is better', crest(100), crest(120, worn), 'worn', false],
    ['a copy that is no longer worn', crest(120), crest(100), 'worn', false],
    ['a copy without the same rolls', ring({}, {}), ring({}), 'kept', false],
    ['a roll without its value', ring({ value: null, inRange: false }), ring({}), 'kept', false],
    ['a roll out of its range', ring({}), ring({ value: 200, inRange: false }), 'kept', false],
  ] as const)('says whether the bands are right: %s', (_, one, other, against, still) => {
    expect(isPair(one, other, against)).toBe(still)
  })
})
