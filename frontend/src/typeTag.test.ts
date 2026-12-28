/** @module-tag unit */
import { describe, expect, it } from 'vitest'
import { checkTypeTag } from './typeTag.fixture'

describe('type tag of a test', () => {
  it.each(['component', 'integration', 'unit'])('accepts one type: %s', (type) => {
    expect(() => checkTypeTag([type])).not.toThrow()
  })

  it.each([
    ['whose task has no list of tags', undefined, 'none'],
    ['without a type', [], 'none'],
    ['with two types', ['component', 'unit'], 'component, unit'],
  ])('refuses a test %s, and names what it found', (_, tags, found) => {
    expect(() => checkTypeTag(tags)).toThrow(`A test has exactly one type tag, found: ${found}`)
  })
})
