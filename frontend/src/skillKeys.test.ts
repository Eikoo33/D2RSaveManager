/** @module-tag unit */
import { describe, expect, it } from 'vitest'
import type { ItemSkillLine, SkillCell } from './api'
import { skillKey } from './skillKeys'

const line = (aura: boolean) => ({ id: 123, aura }) as ItemSkillLine

describe('key of the choice of a skill', () => {
  it('tells apart a skill of a tree, a skill of the items and an aura with the same id', () => {
    expect(skillKey({ id: 123, base: 0 } as SkillCell)).toBe('tree-123')
    expect(skillKey(line(false))).toBe('item-123')
    expect(skillKey(line(true))).toBe('aura-123')
  })
})
