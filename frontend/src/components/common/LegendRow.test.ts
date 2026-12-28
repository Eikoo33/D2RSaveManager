/** @module-tag component */
import { mount } from '@vue/test-utils'
import { beforeEach, describe, expect, it } from 'vitest'
import type { Status } from '../../api'
import { store } from '../../store'
import LegendRow from './LegendRow.vue'

const row = () => mount(LegendRow, { slots: { default: '<span class="sample">Found</span>' } })

beforeEach(() => {
  store.status = { language: 'en' } as Status
})

describe('legend row', () => {
  it('writes the word Legend before its samples', () => {
    const children = [...row().element.children]
    expect(children.map((e) => e.textContent)).toEqual(['Legend', 'Found'])
    expect(children[1].className).toBe('sample')
  })

  it('ends with a help sentence when it is given one', () => {
    expect(row().find('.help').exists()).toBe(false)
    const w = mount(LegendRow, { slots: { default: '<span>Found</span>', help: 'Click an entry.' } })
    expect(w.element.lastElementChild).toBe(w.get('.help').element)
    expect(w.get('.help').text()).toBe('Click an entry.')
  })

  it('is a note named by the same word for a screen reader, in the language of the interface', () => {
    expect(row().attributes()).toMatchObject({ role: 'note', 'aria-label': 'Legend' })
    store.status = { language: 'fr' } as Status
    const w = row()
    expect(w.attributes('aria-label')).toBe('Légende')
    expect(w.get('.legend-title').text()).toBe('Légende')
  })
})
