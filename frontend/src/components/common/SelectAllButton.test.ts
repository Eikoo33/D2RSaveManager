/** @module-tag component */
import { mount } from '@vue/test-utils'
import { beforeEach, describe, expect, it, vi } from 'vitest'
import type { Status } from '../../api'
import { store } from '../../store'
import SelectAllButton from './SelectAllButton.vue'

beforeEach(() => {
  store.status = { language: 'en' } as Status
})

describe('button "Unselect all"', () => {
  it('is a framed button with a decorative empty box of 14 px before its label, in French too', () => {
    const w = mount(SelectAllButton)
    expect(w.text()).toBe('Unselect all')
    expect(w.attributes('type')).toBe('button')
    expect(w.classes()).toContain('small')
    expect(w.classes()).not.toContain('ghost')
    expect(w.element.firstElementChild).toBe(w.get('svg').element)
    expect(w.get('svg').attributes()).toMatchObject({ width: '14', height: '14', 'aria-hidden': 'true' })
    expect(w.findAll('svg rect')).toHaveLength(1)
    expect(w.find('svg path').exists()).toBe(false)

    store.status = { language: 'fr' } as Status
    expect(mount(SelectAllButton).text()).toBe('Tout décocher')
  })
})

describe('button "Select all"', () => {
  it('has a ticked box before its label, in French too', () => {
    const w = mount(SelectAllButton, { props: { ticked: true } })
    expect(w.text()).toBe('Select all')
    expect(w.findAll('svg rect')).toHaveLength(1)
    expect(w.findAll('svg path')).toHaveLength(1)

    store.status = { language: 'fr' } as Status
    expect(mount(SelectAllButton, { props: { ticked: true } }).text()).toBe('Tout cocher')
  })
})

describe('what the parent gives to the button', () => {
  it('is its tooltip, its disabled state and its click', async () => {
    const onClick = vi.fn()
    const w = mount(SelectAllButton, { attrs: { title: 'Untick every selected item', onClick } })
    expect(w.attributes('title')).toBe('Untick every selected item')
    expect(w.attributes('disabled')).toBeUndefined()
    await w.trigger('click')
    expect(onClick).toHaveBeenCalledOnce()

    expect(mount(SelectAllButton, { attrs: { disabled: true } }).attributes('disabled')).toBeDefined()
  })
})
