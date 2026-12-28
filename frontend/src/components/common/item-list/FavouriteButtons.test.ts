/** @module-tag component */
import { enableAutoUnmount, mount } from '@vue/test-utils'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { defineComponent, h } from 'vue'
import type { FavouriteList, Status } from '../../../api'
import { store } from '../../../store'
import FavouriteButtons from './FavouriteButtons.vue'

enableAutoUnmount(afterEach)

beforeEach(() => {
  store.status = { language: 'en' } as Status
  Element.prototype.scrollIntoView = () => {}
})

const LISTS: FavouriteList[] = ['Hammerdin', 'Runes'].map((name) => ({ name, entries: [] }))

const show = (props: { inLists?: string[]; disabled?: boolean } = {}) =>
  mount(FavouriteButtons, { props: { inLists: [], lists: LISTS, ...props }, attachTo: document.body })
type W = ReturnType<typeof show>
const star = (w: W) => w.get<HTMLButtonElement>('button.star')
const menuOpen = (w: W) => w.find('[role="menu"]').exists()

describe('star of the row of an item', () => {
  it('is the only button, framed, and announces a closed menu', () => {
    const w = show()
    expect(w.findAll('button')).toHaveLength(1)
    expect(star(w).classes()).toContain('small')
    expect(star(w).classes()).not.toContain('ghost')
    expect(star(w).attributes('aria-haspopup')).toBe('menu')
    expect(star(w).attributes('aria-expanded')).toBe('false')
  })

  it.each([
    ['en', 'Add to a favourite list', 'In: Hammerdin, Runes', 'Cannot be a favourite'],
    ['fr', 'Ajouter à une liste de favoris', 'Dans : Hammerdin, Runes', 'Ne peut pas être un favori'],
  ])('is hollow without a list, filled and gold in a list, and says it: %s', (language, none, some, cannot) => {
    store.status = { language } as Status
    const look = (w: W) => {
      const b = star(w)
      expect(b.attributes('aria-label')).toBe(b.attributes('title'))
      return [b.text(), b.classes('on'), b.attributes('title')]
    }
    expect(look(show())).toEqual(['☆', false, none])
    expect(look(show({ inLists: ['Hammerdin', 'Runes'] }))).toEqual(['★', true, some])
    expect(look(show({ disabled: true }))).toEqual(['☆', false, cannot])
  })

  it('stays on an item that cannot be a favourite, disabled, without a menu', async () => {
    const w = show({ disabled: true })
    expect(star(w).attributes('disabled')).toBeDefined()
    await star(w).trigger('click')
    expect(menuOpen(w)).toBe(false)
  })

  it('opens the menu of the lists, ticked when the item is in it, without a click on the row', async () => {
    const rowClick = vi.fn()
    const row = defineComponent({
      setup: () => () => h('div', { onClick: rowClick }, [h(FavouriteButtons, { inLists: ['Runes'], lists: LISTS })]),
    })
    const w = mount(row, { attachTo: document.body })
    await w.get('button.star').trigger('click')
    expect(w.get('button.star').attributes('aria-expanded')).toBe('true')
    const boxes = w.findAll<HTMLInputElement>('[role="menu"] input[type="checkbox"]')
    expect(boxes.map((b) => b.element.checked)).toEqual([false, true])
    await boxes[0].trigger('click')
    expect(rowClick).not.toHaveBeenCalled()
  })

  it('asks for the change of a list or for a new list, then closes the menu', async () => {
    const w = show({ inLists: ['Runes'] })
    await star(w).trigger('click')
    await w.findAll('input[type="checkbox"]')[1].setValue(false)
    expect(w.emitted('toggle')).toEqual([['Runes', false]])
    expect(menuOpen(w)).toBe(false)
    await star(w).trigger('click')
    await w.get('input[type="text"]').setValue('Sorc')
    await w.get('form').trigger('submit')
    expect(w.emitted('create')).toEqual([['Sorc']])
    expect(menuOpen(w)).toBe(false)
  })

  it('asks to manage the lists, and closes the menu', async () => {
    const w = show({ inLists: ['Runes'] })
    await star(w).trigger('click')
    await w.get('button.manage').trigger('click')
    expect(w.emitted('manage')).toHaveLength(1)
    expect(menuOpen(w)).toBe(false)
  })

  it('closes the menu on Escape, which gives the focus back to the star, or on a second click', async () => {
    const w = show()
    star(w).element.focus()
    await star(w).trigger('click')
    expect(document.activeElement).not.toBe(star(w).element)
    await w.get('[role="menu"]').trigger('keydown', { key: 'Escape' })
    expect(menuOpen(w)).toBe(false)
    expect(document.activeElement).toBe(star(w).element)
    await star(w).trigger('click')
    await star(w).trigger('click')
    expect(menuOpen(w)).toBe(false)
  })

  it('closes the menu on a press elsewhere, not on a press inside it', async () => {
    const w = show()
    await star(w).trigger('click')
    await w.get('[role="menu"]').trigger('mousedown')
    expect(menuOpen(w)).toBe(true)
    document.body.dispatchEvent(new MouseEvent('mousedown', { bubbles: true }))
    await w.vm.$nextTick()
    expect(menuOpen(w)).toBe(false)
  })
})
