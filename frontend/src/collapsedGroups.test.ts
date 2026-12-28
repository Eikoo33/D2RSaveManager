/** @module-tag unit */
import { beforeEach, describe, expect, it } from 'vitest'
import { useCollapsedGroups } from './collapsedGroups'

const KEY = 'd2r.collapsedGroups.test'

const groups = () =>
  useCollapsedGroups(
    () => KEY,
    () => [],
    () => false,
  )

beforeEach(() => localStorage.clear())

describe('collapsed groups', () => {
  it('replaces the collapsed groups at once and remembers them, and clears the forced openings', () => {
    const g = groups()
    g.toggle('a')
    g.forceOpen('b')
    g.setCollapsed(['b', 'c'])
    expect(['a', 'b', 'c'].map(g.isCollapsed)).toEqual([false, true, true])
    expect(JSON.parse(localStorage.getItem(KEY)!)).toEqual(['b', 'c'])
    expect(['a', 'b', 'c'].map(groups().isCollapsed)).toEqual([false, true, true])
    g.setCollapsed([])
    expect(['a', 'b', 'c'].map(g.isCollapsed)).toEqual([false, false, false])
    expect(JSON.parse(localStorage.getItem(KEY)!)).toEqual([])
  })
})
