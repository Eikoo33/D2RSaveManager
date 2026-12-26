import { mount } from '@vue/test-utils'
import { beforeEach, describe, expect, it } from 'vitest'
import type { Status } from '../api'
import { store } from '../store'
import OverlayCardTabs from './OverlayCardTabs.vue'

beforeEach(() => {
  store.status = { language: 'en', itemLanguage: 'fr' } as Status
})

const open = () => mount(OverlayCardTabs, { props: { tabs: ['copies', 'set'], modelValue: 'copies' } })

describe('tab bar of the card of the overlay', () => {
  it.each([
    ['en', ['Copies', 'Set']],
    ['fr', ['Exemplaires', 'Ensemble']],
  ])('names its tabs in the language of the interface (%s) and tells the open one', (language, labels) => {
    store.status = { language, itemLanguage: language === 'en' ? 'fr' : 'en' } as Status
    const w = open()
    expect(w.findAll('[role=tablist] > button').map((b) => [b.text(), b.attributes('aria-selected')])).toEqual([
      [labels[0], 'true'],
      [labels[1], 'false'],
    ])
  })

  it('opens the tab that the mouse clicks', async () => {
    const w = open()
    await w.findAll('button')[1].trigger('click')
    expect(w.emitted('update:modelValue')).toEqual([['set']])
  })

  it('is not there for a single tab', () => {
    const w = mount(OverlayCardTabs, { props: { tabs: ['copies'], modelValue: 'copies' } })
    expect(w.find('[role=tablist]').exists()).toBe(false)
  })
})
