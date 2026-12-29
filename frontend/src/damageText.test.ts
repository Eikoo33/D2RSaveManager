/** @module-tag unit */
import { describe, expect, it } from 'vitest'
import type { CharacterStats, DamageLine } from './api'
import { attackDamage } from './damageText'
import { damageLine } from './selectedSkills.fixture'
import { characterStats, statsWithSkills, TWO_WEAPONS } from './statValues.fixture'

const PHYSICAL = damageLine('physical', 1, 3)
const COLD = damageLine('cold', 15, 45)
const FIRE = damageLine('fire', 1, 2)
const stats = (over: Partial<CharacterStats>): CharacterStats => ({ ...characterStats([[PHYSICAL], [COLD]]), ...over })

describe('damage of the normal attack of a character', () => {
  it('is the one with the items of the weapon set, when no skill changes a value or the damage', () => {
    expect(attackDamage(stats({ withSkills: [null, null] }), 0)).toEqual([PHYSICAL])
    expect(attackDamage(stats({ withSkills: [null, statsWithSkills()] }), 1)).toEqual([COLD])
  })

  it('is the one with the skills when they change it', () => {
    const withSkills = [statsWithSkills({ damage: [PHYSICAL, FIRE] }), null]
    expect(attackDamage(stats({ withSkills }), 0)).toEqual([PHYSICAL, FIRE])
    expect(attackDamage(stats({ withSkills }), 1)).toEqual([COLD])
  })

  it('holds the damages of both weapons in hand, each with the skills when they change it', () => {
    const weapon = (damage: DamageLine[], skilled?: DamageLine[]) => ({
      ...TWO_WEAPONS[0]!,
      damage,
      withSkills: skilled ? { attackRating: null, damage: skilled } : null,
    })
    const twoWeapons = [[weapon([PHYSICAL]), weapon([PHYSICAL], [PHYSICAL, COLD])], null]
    const both = stats({ damage: [null, [FIRE]], twoWeapons })
    expect(attackDamage(both, 0)).toEqual([PHYSICAL, PHYSICAL, COLD])
    expect(attackDamage(both, 1)).toEqual([FIRE])
  })
})
