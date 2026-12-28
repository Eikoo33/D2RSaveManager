/** @module-tag unit */
import { describe, expect, it } from 'vitest'
import type { DescribedItem, RolledValue } from './api'
import { rollLines } from './rolls'

const roll = (over: Partial<RolledValue>): RolledValue => ({
  place: 'properties',
  value: 34,
  min: 30,
  max: 50,
  inRange: true,
  ...over,
})
const lines = (...rolls: RolledValue[]) =>
  rollLines({
    properties: ['+10 to Strength', '34% Better Chance of Getting Magic Items'],
    setBonuses: ['+15 to Vitality', '+30 to Life'],
    rolls,
  } as DescribedItem)

describe('rolls of an item', () => {
  it('have the text of their line, in the properties or in the bonuses of the set', () => {
    expect(lines(roll({ line: 1 }), roll({ place: 'setBonuses', line: 1 })).map((l) => l.text)).toEqual([
      '34% Better Chance of Getting Magic Items',
      '+30 to Life',
    ])
  })

  it('have their own text when no line of the card shows them, but the sockets, which have no text', () => {
    const zeal = roll({ value: null, inRange: false, text: '+2 to Zeal (Paladin Only)' })
    expect(lines(zeal, roll({ place: 'sockets' })).map((l) => l.text)).toEqual(['+2 to Zeal (Paladin Only)', undefined])
  })

  it.each([
    ['at its lowest value', roll({ value: 30 }), 0],
    ['between its ends', roll({ value: 35 }), 0.25],
    ['at its best value', roll({ value: 50 }), 1],
    ['at the best value of a negative range', roll({ value: -70, min: -90, max: -70 }), 1],
    ['at the lowest value of a negative range', roll({ value: -90, min: -90, max: -70 }), 0],
    ['out of its range', roll({ value: 207, min: 250, max: 300, inRange: false }), null],
    ['missing', roll({ value: null, inRange: false }), null],
  ])('have their position in their range: %s', (_, value, position) => {
    expect(lines(value)[0].position).toBe(position)
  })
})
