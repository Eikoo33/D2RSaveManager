/** @module-tag component */
import { mount } from '@vue/test-utils'
import { beforeEach, describe, expect, it } from 'vitest'
import type { Status } from '../../../api'
import goldImage from '../../../assets/gold.png'
import { store } from '../../../store'
import GoldLine from './GoldLine.vue'

const line = (place: 'character' | 'personalStash' | 'stash', amount = 2500000) =>
  mount(GoldLine, { props: { place, amount } })
/** text on one line, the thin spaces of the French numbers written as plain ones */
const text = (w: ReturnType<typeof line>) => w.text().replace(/\s+/g, ' ')

beforeEach(() => {
  store.status = { language: 'en' } as Status
})

describe('gold line', () => {
  it('shows the picture of the gold, then the place, then the amount', () => {
    const w = line('character')
    expect([...w.element.children].map((e) => e.tagName)).toEqual(['IMG', 'SPAN', 'B'])
    expect(w.get('img').attributes()).toMatchObject({ src: goldImage, alt: 'Gold' })
    expect(w.get('img + span').text()).toBe('Character:')
    expect(w.get('b').text()).toBe('2,500,000')
  })

  it.each([
    ['en', 'character', 'Character: 0'],
    ['en', 'personalStash', 'Personal stash: 0'],
    ['en', 'stash', 'Stash: 0'],
    ['fr', 'character', 'Personnage : 0'],
    ['fr', 'personalStash', 'Coffre personnel : 0'],
    ['fr', 'stash', 'Coffre : 0'],
  ] as const)('names the place in %s (%s)', (language, place, said) => {
    store.status = { language } as Status
    expect(text(line(place, 0))).toBe(said)
  })

  it('follows the language of the interface for the amount and the name of the picture', () => {
    store.status = { language: 'fr' } as Status
    const w = line('stash')
    expect(text(w)).toBe('Coffre : 2 500 000')
    expect(w.get('img').attributes('alt')).toBe('Or')
  })
})
