import { enableAutoUnmount, mount } from '@vue/test-utils'
import { afterEach, beforeEach, describe, expect, it } from 'vitest'
import type { SourceLine, Status } from '../api'
import { store } from '../store'
import SourcedValue from './SourcedValue.vue'

const LINES: SourceLine[] = [
  { kind: 'base', name: null, pieces: null, itemId: null, value: 30 },
  { kind: 'item', name: 'Shako', pieces: null, itemId: 'shako', value: 15 },
]

/** cell of the value 45, in the page: the focus needs it */
const cell = (props: Partial<InstanceType<typeof SourcedValue>['$props']> = {}) =>
  mount(SourcedValue, {
    props: { lines: LINES, total: 45, ...props },
    slots: { default: '45', after: '(30)' },
    attachTo: document.body,
  })
type W = ReturnType<typeof cell>
const value = (w: W) => w.get<HTMLElement>('button.value')
const isOpen = (w: W) => w.find('.sources').exists()

enableAutoUnmount(afterEach)
beforeEach(() => {
  store.status = { language: 'en' } as Status
})

describe('value with its detail by source', () => {
  it('is a button that says whether its detail is open; what follows the value stays out of it', async () => {
    const w = cell()
    expect(value(w).text()).toBe('45')
    expect(w.text()).toBe('45(30)')
    expect(value(w).attributes('aria-expanded')).toBe('false')
    value(w).element.focus()
    await w.vm.$nextTick()
    expect(value(w).attributes('aria-expanded')).toBe('true')
  })

  it('is a plain text without a source', async () => {
    const w = cell({ lines: [] })
    expect(w.text()).toBe('45(30)')
    expect(w.find('button').exists()).toBe(false)
    expect(w.attributes('tabindex')).toBeUndefined()
    await w.trigger('mouseenter')
    await w.trigger('focusin')
    expect(isOpen(w)).toBe(false)
  })

  it('shows its detail while the pointer is on it', async () => {
    const w = cell()
    expect(isOpen(w)).toBe(false)
    await w.trigger('mouseenter')
    expect(isOpen(w)).toBe(true)
    await w.trigger('mouseleave')
    expect(isOpen(w)).toBe(false)
  })

  it('pins its detail with the focus: it stays when the pointer leaves, until the focus goes elsewhere', async () => {
    const w = cell()
    await w.trigger('mouseenter')
    value(w).element.focus()
    // a real click gives the focus first: it must not close what the focus has just opened
    await value(w).trigger('click')
    await w.trigger('mouseleave')
    expect(isOpen(w)).toBe(true)
    value(w).element.blur()
    await w.vm.$nextTick()
    expect(isOpen(w)).toBe(false)
  })

  it('closes its pinned detail with Escape, under the pointer too, and opens it again on a click', async () => {
    const w = cell()
    await w.trigger('mouseenter')
    value(w).element.focus()
    await value(w).trigger('keydown', { key: 'Escape' })
    expect(isOpen(w)).toBe(false)
    expect(document.activeElement).toBe(value(w).element)
    await value(w).trigger('click')
    expect(isOpen(w)).toBe(true)
  })

  it('keeps Escape from the page while it closes a detail, and leaves it otherwise', async () => {
    const heard: string[] = []
    const onKey = (e: KeyboardEvent) => heard.push(e.key)
    document.addEventListener('keydown', onKey)
    const w = cell()
    value(w).element.focus()
    await value(w).trigger('keydown', { key: 'Escape' })
    expect(heard).toEqual([])
    await value(w).trigger('keydown', { key: 'Escape' })
    expect(heard).toEqual(['Escape'])
    document.removeEventListener('keydown', onKey)
  })

  it('makes a link of each item once pinned: a click asks to show the item, and the detail stays', async () => {
    const w = cell()
    await w.trigger('mouseenter')
    expect(w.find('.sources button').exists()).toBe(false)
    value(w).element.focus()
    await w.vm.$nextTick()
    const links = w.findAll<HTMLElement>('.sources button.link')
    expect(links.map((l) => l.text())).toEqual(['Shako'])
    links[0].element.focus()
    await links[0].trigger('click')
    await w.trigger('mouseleave')
    expect(w.emitted('pick')).toEqual([['shako']])
    expect(isOpen(w)).toBe(true)
  })

  it('names the items of a damage without a link, even once pinned', async () => {
    const source = { kind: 'item' as const, name: 'Shako', pieces: null, itemId: 'shako', min: 1, max: 4 }
    const damage = [{ kind: 'physical' as const, min: 1, max: 4, seconds: null, sources: [source] }]
    const w = cell({ lines: [], damage, total: { min: 1, max: 4 } })
    value(w).element.focus()
    await w.vm.$nextTick()
    expect(w.get('.sources').text()).toContain('Shako')
    expect(w.find('.sources button').exists()).toBe(false)
  })

  it('gives the focus back to the value when Escape closes the detail from one of its links', async () => {
    const w = cell()
    value(w).element.focus()
    await w.vm.$nextTick()
    const link = w.get<HTMLElement>('.sources button.link')
    link.element.focus()
    await link.trigger('keydown', { key: 'Escape' })
    expect(isOpen(w)).toBe(false)
    expect(document.activeElement).toBe(value(w).element)
  })
})
