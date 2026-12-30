/** @module-tag component */
import { enableAutoUnmount, mount } from '@vue/test-utils'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import type { FavouriteItem, FavouriteList, Status } from '../../../api'
import { store } from '../../../store'
import ButtonIcon from '../ButtonIcon.vue'
import FavouriteListMenu from './FavouriteListMenu.vue'

enableAutoUnmount(afterEach)

const list = (name: string, size: number): FavouriteList => ({ name, entries: Array(size).fill({} as FavouriteItem) })
const LISTS = [list('Hammerdin', 1), list('Runes', 12)]

const scroll = vi.fn()

beforeEach(() => {
  store.status = { language: 'en' } as Status
  scroll.mockClear()
  Element.prototype.scrollIntoView = scroll
})

const show = (props: { lists?: FavouriteList[]; checked?: string[] } = {}) =>
  mount(FavouriteListMenu, { props: { lists: LISTS, ...props }, attachTo: document.body })

describe('menu of the favourite lists', () => {
  it('has a title band, which names it, in English and in French', () => {
    const w = show()
    expect(w.get('.card-band').text()).toBe('★ Favourite lists')
    expect(w.attributes('role')).toBe('menu')
    expect(w.attributes('aria-label')).toBe('Favourite lists')
    store.status = { language: 'fr' } as Status
    expect(show().get('.card-band').text()).toBe('★ Listes de favoris')
  })

  it('shows one line per list with its number of items, ticked and lit when the item is in it', () => {
    const lines = show({ checked: ['Runes'] }).findAll('[role="menuitemcheckbox"]')
    expect(lines.map((l) => l.findAll('span').map((s) => s.text()))).toEqual([
      ['Hammerdin', '1 item'],
      ['Runes', '12 items'],
    ])
    expect(lines.map((l) => l.get('input').element.checked)).toEqual([false, true])
    expect(lines.map((l) => l.attributes('aria-checked'))).toEqual(['false', 'true'])
    expect(lines.map((l) => l.classes('on'))).toEqual([false, true])
  })

  it('asks to add the item to a list that is ticked, to remove it from one that is unticked', async () => {
    const w = show({ checked: ['Runes'] })
    const boxes = w.findAll('input[type="checkbox"]')
    await boxes[0].setValue(true)
    await boxes[1].setValue(false)
    expect(w.emitted('toggle')).toEqual([
      ['Hammerdin', true],
      ['Runes', false],
    ])
  })

  it('shows one button per list, without a tick, for several items', async () => {
    const w = show()
    expect(w.find('input[type="checkbox"]').exists()).toBe(false)
    const lines = w.findAll('button[role="menuitem"]')
    expect(lines.map((l) => l.findAll('span').map((s) => s.text()))).toEqual([
      ['Hammerdin', '1 item'],
      ['Runes', '12 items'],
    ])
    await lines[1].trigger('click')
    expect(w.emitted('add')).toEqual([['Runes']])
  })

  it('always shows the field of a new list, whose trimmed name is emitted, never an empty one', async () => {
    const w = show({ lists: [] })
    const field = w.get('input[type="text"]')
    expect(field.attributes('placeholder')).toBe('Name of the new list')
    expect(field.attributes('aria-label')).toBe('Name of the new list')
    const create = w.get('button.create')
    expect(create.text()).toBe('Create')
    expect(create.getComponent(ButtonIcon).props('name')).toBe('add')
    expect(create.attributes('disabled')).toBeDefined()
    await field.setValue('   ')
    expect(create.attributes('disabled')).toBeDefined()
    await w.get('form').trigger('submit')
    expect(w.emitted('create')).toBeUndefined()
    await field.setValue('  Sorc gear ')
    expect(create.attributes('disabled')).toBeUndefined()
    await w.get('form').trigger('submit')
    expect(w.emitted('create')).toEqual([['Sorc gear']])
  })

  it.each([
    ['en', 'Manage the lists'],
    ['fr', 'Gérer les listes'],
  ])('ends with a link to manage the lists of a single item, not of several ones (%s)', async (language, label) => {
    store.status = { language } as Status
    expect(show().find('button.manage').exists()).toBe(false)
    const w = show({ checked: [] })
    const link = w.get('button.manage')
    expect(w.element.lastElementChild!.contains(link.element)).toBe(true)
    expect(link.classes()).toContain('link')
    expect(link.text()).toBe(label)
    await link.trigger('click')
    expect(w.emitted('manage')).toHaveLength(1)
  })

  it('asks to close on Escape', async () => {
    const w = show()
    await w.trigger('keydown', { key: 'Escape' })
    expect(w.emitted('escape')).toHaveLength(1)
  })

  // Tab goes on to the page, where focusTrap.ts listens to it
  it('keeps every key but Tab from what holds the menu; the up and down arrows do nothing', () => {
    const w = show()
    const received: string[] = []
    const listen = (e: KeyboardEvent) => received.push(e.key)
    document.body.addEventListener('keydown', listen)
    const press = (key: string) =>
      w
        .get('input[type="text"]')
        .element.dispatchEvent(new KeyboardEvent('keydown', { key, bubbles: true, cancelable: true }))
    // false: the browser does nothing with the key, neither scrolls the list behind
    expect(['ArrowUp', 'ArrowDown', 'Enter', ' ', 'Escape'].map(press)).toEqual([false, false, true, true, true])
    expect(received).toEqual([])
    press('Tab')
    expect(received).toEqual(['Tab'])
    document.body.removeEventListener('keydown', listen)
  })

  it('takes the focus itself on a click on its band, rather than leaving it to the list behind', () => {
    expect(show().attributes('tabindex')).toBe('-1')
  })

  it.each([
    ['a ticked line', { checked: [] }, 'input[type="checkbox"]'],
    ['a button', {}, 'button[role="menuitem"]'],
    ['the field of a new list, without a list', { lists: [], checked: [] }, 'input[type="text"]'],
  ])('comes whole into view and gives the focus to its first element: %s', (_, props, first) => {
    const w = show(props)
    expect(document.activeElement).toBe(w.get(first).element)
    expect(scroll).toHaveBeenCalledExactlyOnceWith({ block: 'nearest' })
    expect(scroll.mock.contexts[0]).toBe(w.element)
  })

  it('keeps the focus while it is open, and gives it back to its opener when it closes', () => {
    const opener = document.body.appendChild(document.createElement('button'))
    opener.focus()
    const w = show()
    const field = w.get<HTMLInputElement>('input[type="text"]').element
    field.focus()
    // "Create" is disabled: the field is the last element that Tab can reach
    field.dispatchEvent(new KeyboardEvent('keydown', { key: 'Tab', bubbles: true, cancelable: true }))
    expect(document.activeElement).toBe(w.get('button[role="menuitem"]').element)
    w.unmount()
    expect(document.activeElement).toBe(opener)
    opener.remove()
  })
})
