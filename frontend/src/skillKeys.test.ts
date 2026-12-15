import { describe, expect, it } from 'vitest'
import type { ItemSkillLine, SkillCell } from './api'
import { skillKey } from './skillKeys'

const line = (aura: boolean) => ({ id: 123, aura }) as ItemSkillLine

describe('clé de choix d’une compétence', () => {
  it('distingue une compétence d’arbre, une compétence des objets et une aura de même id', () => {
    expect(skillKey({ id: 123, base: 0 } as SkillCell)).toBe('tree-123')
    expect(skillKey(line(false))).toBe('item-123')
    expect(skillKey(line(true))).toBe('aura-123')
  })
})
