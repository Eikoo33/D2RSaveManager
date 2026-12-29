/** @module-tag unit */
import { describe, expect, it } from 'vitest'
import type { ItemRecord } from './api'
import { hasSecondWeaponSet } from './weaponSets'

const at = (location: string, x: number) => ({ location, x }) as ItemRecord

describe('weapon set II', () => {
  it('holds something when an item is equipped in the slot 11 or 12', () => {
    expect(hasSecondWeaponSet([at('equipped', 4), at('equipped', 11)])).toBe(true)
    expect(hasSecondWeaponSet([at('equipped', 12)])).toBe(true)
    expect(hasSecondWeaponSet([at('equipped', 4), at('stash', 11)])).toBe(false)
  })
})
