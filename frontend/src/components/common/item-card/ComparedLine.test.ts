/** @module-tag component */
import { mount } from '@vue/test-utils'
import { beforeEach, describe, expect, it } from 'vitest'
import type { Status } from '../../../api'
import type { LineGap } from '../../../cardPair'
import { store } from '../../../store'
import ComparedLine from './ComparedLine.vue'

const line = (gap?: LineGap) => mount(ComparedLine, { props: { text: 'Fire Resist +44%', gap } })
/** what the eye reads, then what a screen reader says in its place */
const read = (gap: LineGap) => {
  const w = line(gap)
  return [w.get('.gap [aria-hidden="true"]').text(), w.get('.gap .spoken').text()]
}

beforeEach(() => {
  // the interface in French, the items in English: the line follows the language of the items
  store.status = { language: 'fr', itemLanguage: 'en' } as Status
})

describe('line of a card compared with another one', () => {
  it('is its text alone when it does not differ', () => {
    expect(line().html()).toBe('Fire Resist +44%')
  })

  it('has the colour of its card, and the distance to the other one', () => {
    const w = line({ tone: 'worse', gaps: [3] })
    expect(w.classes()).toEqual(['compared', 'worse'])
    expect(w.text()).toContain('Fire Resist +44%')
    expect(read({ tone: 'worse', gaps: [3] })).toEqual(['▼ 3', '3 less'])
    expect(read({ tone: 'better', gaps: [3] })).toEqual(['▲ 3', '3 more'])
    expect(w.find('.bare').exists()).toBe(false)
  })

  it('gives one distance per value of the line', () => {
    expect(read({ tone: 'better', gaps: [0, 2] })).toEqual(['▲ 0 / 2', 'the same, 2 more'])
  })

  it('gives the compared values under a line that counts the socketed items', () => {
    const w = line({ tone: 'worse', gaps: [4], bare: [26] })
    expect(w.get('.bare').text()).toBe('26 without its socketed items')
    store.status = { language: 'en', itemLanguage: 'fr' } as Status
    expect(line({ tone: 'worse', gaps: [4, 0], bare: [26, 30] }).get('.bare').text()).toBe('26 / 30 sans ses objets sertis')
    expect(read({ tone: 'worse', gaps: [4] })[1]).toBe('4 de moins')
  })
})
