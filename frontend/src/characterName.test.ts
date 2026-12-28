/** @module-tag unit */
import { describe, expect, it } from 'vitest'
import { nameSize } from './characterName'

describe('size of the name of a character', () => {
  it.each([
    ['Azula', undefined],
    ['MuleItemIII', undefined],
    ['Mule-OneHand', 'long'],
    ['MuleSC-Resist', 'long'],
    ['MuleSocketVIII', 'longest'],
    ['TestExpensionHC', 'longest'],
  ])('gives %s the step %s, by its length', (name, step) => {
    expect(nameSize(name)).toBe(step)
  })
})
