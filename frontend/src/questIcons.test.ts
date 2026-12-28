/** @module-tag unit */
import { describe, expect, it } from 'vitest'
import { questIcon } from './questIcons'
import denOfEvil from './assets/quests/a1q1.png'
import siege from './assets/quests/a5q2.png'

/** identifiers of the 27 quests of the API, in the order of the save */
const QUEST_IDS = [1, 2, 3, 4, 5].flatMap((act) =>
  Array.from({ length: act === 4 ? 3 : 6 }, (_, i) => `a${act}q${i + 1}`),
)

describe('icons of the quests', () => {
  it('finds each quest by its identifier', () => {
    expect(questIcon('a1q1')).toBe(denOfEvil)
    expect(questIcon('a5q2')).toBe(siege)
    expect(QUEST_IDS).toHaveLength(27)
    expect(QUEST_IDS.filter((id) => !questIcon(id))).toEqual([])
  })

  it('finds nothing for an unknown identifier', () => {
    expect(questIcon('a4q4')).toBeUndefined()
    expect(questIcon('')).toBeUndefined()
  })
})
