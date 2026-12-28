/** @module-tag component */
import { enableAutoUnmount, mount } from '@vue/test-utils'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import type { Status } from '../../api'
import { store } from '../../store'
import SizeSelect from './SizeSelect.vue'

const LABELS = [
  'any',
  '1×1',
  '1×2',
  '1×3',
  '2×1',
  '2×2',
  '2×3',
  '2×4',
]

/** selector attached to the document (focus, clicks outside), with a simulated v-model */
function select(modelValue = '') {
  const w = mount(SizeSelect, {
    props: { id: 'room', labelId: 'room-label', modelValue, 'onUpdate:modelValue': (v: string) => w.setProps({ modelValue: v }) },
    attachTo: document.body,
  })
  return w
}
type W = ReturnType<typeof select>

const trigger = (w: W) => w.get('button.trigger')
const listbox = (w: W) => w.find('[role="listbox"]')
const activeLabel = (w: W) => w.get('[role="option"].active .label').text()
const key = (w: W, k: string) => listbox(w).trigger('keydown', { key: k })

enableAutoUnmount(afterEach)

beforeEach(() => {
  store.status = { language: 'en' } as Status
})

describe('choice of the size searched on the mules', () => {
  it('shows the chosen size, without a shape for "any", closed', () => {
    const w = select()
    const button = trigger(w)
    expect(button.get('.label').text()).toBe('any')
    expect(button.find('.shape').exists()).toBe(false)
    expect(button.classes()).toEqual(['trigger'])
    expect(button.attributes('title')).toBe(
      'Show the mules that still have room for an item of this size, the emptiest first',
    )
    expect(button.attributes('aria-haspopup')).toBe('listbox')
    expect(button.attributes('aria-expanded')).toBe('false')
    expect(listbox(w).exists()).toBe(false)
  })

  it('is tied to the label of its field, and reads the chosen size after it', async () => {
    const w = select('2x2')
    const button = trigger(w)
    expect(button.attributes('id')).toBe('room')
    expect(button.attributes('aria-labelledby')).toBe('room-label room-value')
    expect(w.get('#room-value').text()).toBe('2×2')
    await button.trigger('click')
    expect(listbox(w).attributes('aria-labelledby')).toBe('room-label')
  })

  it('draws the shape of the chosen size cell by cell and marks the button as active', () => {
    const button = trigger(select('2x3'))
    expect(button.get('.label').text()).toBe('2×3')
    expect(button.classes()).toEqual(['trigger', 'on'])
    const shape = button.get('.shape')
    expect(shape.attributes('style')).toBe('--w: 2; --h: 3;')
    expect(shape.findAll('.cell')).toHaveLength(6)
  })

  it('goes back to "any" for an unknown size', () => {
    expect(trigger(select('9x9')).get('.label').text()).toBe('any')
  })

  it('speaks French', () => {
    store.status = { language: 'fr' } as Status
    const w = select('1x2')
    expect(trigger(w).get('.label').text()).toBe('1×2')
    expect(trigger(select()).get('.label').text()).toBe('toutes')
    expect(trigger(w).attributes('title')).toBe(
      'Affiche les mules qui ont encore de la place pour un objet de cette taille, les plus libres d’abord',
    )
  })

  it('opens the list on a click, on the chosen size, with the focus, and closes it on the second click', async () => {
    const w = select('1x3')
    await trigger(w).trigger('click')
    expect(trigger(w).attributes('aria-expanded')).toBe('true')
    const list = listbox(w)
    expect(list.attributes('tabindex')).toBe('-1')
    expect(list.attributes('aria-activedescendant')).toBe('size-opt-3')
    expect(document.activeElement).toBe(list.element)
    const options = w.findAll('[role="option"]')
    expect(options.map((o) => o.get('.label').text())).toEqual(LABELS)
    expect(options.map((o) => o.attributes('id'))).toEqual(LABELS.map((_, i) => `size-opt-${i}`))
    expect(options.map((o) => o.attributes('aria-selected'))).toEqual(LABELS.map((_, i) => String(i === 3)))
    expect(options[3].classes()).toEqual(['active', 'selected'])
    expect(options[0].find('.shape').exists()).toBe(false)
    expect(options[7].get('.shape').attributes('style')).toBe('--w: 2; --h: 4;')
    expect(options[7].findAll('.cell')).toHaveLength(8)
    await trigger(w).trigger('click')
    expect(listbox(w).exists()).toBe(false)
    expect(trigger(w).attributes('aria-expanded')).toBe('false')
  })

  it('chooses a size on a click, shows it, closes the list and gives the focus back to the button', async () => {
    const w = select()
    await trigger(w).trigger('click')
    const option = w.findAll('[role="option"]')[5]
    await option.trigger('mouseenter')
    expect(activeLabel(w)).toBe('2×2')
    await option.trigger('click')
    expect(w.emitted('update:modelValue')).toEqual([['2x2']])
    expect(listbox(w).exists()).toBe(false)
    expect(trigger(w).get('.label').text()).toBe('2×2')
    expect(document.activeElement).toBe(trigger(w).element)
  })

  it.each(['ArrowDown', 'ArrowUp', 'Enter', ' '])('opens the list from the button with the key "%s"', async (k) => {
    const w = select()
    const event = new KeyboardEvent('keydown', { key: k, cancelable: true })
    trigger(w).element.dispatchEvent(event)
    await vi.waitFor(() => expect(listbox(w).exists()).toBe(true))
    expect(event.defaultPrevented).toBe(true)
  })

  it('does not open the list with another key', async () => {
    const w = select()
    await trigger(w).trigger('keydown', { key: 'a' })
    expect(listbox(w).exists()).toBe(false)
  })

  it('goes through the list with the keyboard, without leaving it, and chooses with Enter', async () => {
    const w = select()
    await trigger(w).trigger('click')
    await key(w, 'ArrowUp')
    expect(activeLabel(w)).toBe('any')
    await key(w, 'ArrowDown')
    await key(w, 'ArrowDown')
    expect(activeLabel(w)).toBe('1×2')
    expect(listbox(w).attributes('aria-activedescendant')).toBe('size-opt-2')
    await key(w, 'End')
    await key(w, 'ArrowDown')
    expect(listbox(w).attributes('aria-activedescendant')).toBe('size-opt-7')
    expect(activeLabel(w)).toBe('2×4')
    await key(w, 'ArrowUp')
    expect(activeLabel(w)).toBe('2×3')
    await key(w, 'Home')
    expect(activeLabel(w)).toBe('any')
    await key(w, 'End')
    await key(w, 'Enter')
    expect(w.emitted('update:modelValue')).toEqual([['2x4']])
    expect(listbox(w).exists()).toBe(false)
  })

  it('keeps the keys of the list from scrolling the page', async () => {
    const w = select()
    await trigger(w).trigger('click')
    const prevented = ['ArrowDown', 'Home', ' '].map((k) => {
      const event = new KeyboardEvent('keydown', { key: k, cancelable: true })
      listbox(w).element.dispatchEvent(event)
      return event.defaultPrevented
    })
    expect(prevented).toEqual([true, true, true])
  })

  it('chooses with Space', async () => {
    const w = select('2x4')
    await trigger(w).trigger('click')
    await key(w, 'Home')
    await key(w, ' ')
    expect(w.emitted('update:modelValue')).toEqual([['']])
  })

  it.each(['Escape', 'Tab'])('closes the list without a choice with the key "%s"', async (k) => {
    const w = select()
    await trigger(w).trigger('click')
    await key(w, k)
    expect(listbox(w).exists()).toBe(false)
    expect(w.emitted('update:modelValue')).toBeUndefined()
  })

  it('tells the page that Escape has closed the list, and leaves Tab to the browser', async () => {
    const heard: [string, boolean][] = []
    const listen = (e: KeyboardEvent) => heard.push([e.key, e.defaultPrevented])
    window.addEventListener('keydown', listen)
    const w = select()
    for (const k of ['Tab', 'Escape']) {
      await trigger(w).trigger('click')
      await key(w, k)
    }
    window.removeEventListener('keydown', listen)
    expect(heard).toEqual([
      ['Tab', false],
      ['Escape', true],
    ])
  })

  it('ignores the other keys in the list', async () => {
    const w = select()
    await trigger(w).trigger('click')
    await key(w, 'a')
    expect(listbox(w).exists()).toBe(true)
    expect(activeLabel(w)).toBe('any')
  })

  it('closes on a click elsewhere, not on a click in the list, then no longer listens to the page', async () => {
    const outside = document.createElement('div')
    document.body.appendChild(outside)
    const remove = vi.spyOn(document, 'removeEventListener')
    const w = select()
    await trigger(w).trigger('click')
    await listbox(w).trigger('mousedown')
    expect(listbox(w).exists()).toBe(true)
    outside.dispatchEvent(new MouseEvent('mousedown', { bubbles: true }))
    await w.vm.$nextTick()
    expect(listbox(w).exists()).toBe(false)
    expect(remove).toHaveBeenCalledWith('mousedown', expect.any(Function))
    outside.remove()
  })

  it('stops listening to the clicks of the page when the selector disappears with its list open', async () => {
    const add = vi.spyOn(document, 'addEventListener')
    const remove = vi.spyOn(document, 'removeEventListener')
    const w = select()
    await trigger(w).trigger('click')
    const listener = add.mock.calls.find(([type]) => type === 'mousedown')![1]
    w.unmount()
    expect(remove).toHaveBeenCalledWith('mousedown', listener)
  })
})
