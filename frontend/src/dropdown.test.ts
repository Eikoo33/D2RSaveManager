/** @module-tag component */
import { mount } from '@vue/test-utils'
import { afterEach, describe, expect, it, vi } from 'vitest'
import { defineComponent, ref } from 'vue'
import { useDropdown } from './dropdown'

const Host = defineComponent({
  setup() {
    const root = ref<HTMLElement | null>(null)
    return { root, ...useDropdown(root) }
  },
  template: `
    <span ref="root" class="host">
      <button class="show" @click="show" />
      <button class="close" @click="close" />
      <ul v-if="open" class="list floats"><li class="option" /></ul>
    </span>`,
})

function clickOutside() {
  const outside = document.body.appendChild(document.createElement('div'))
  outside.dispatchEvent(new MouseEvent('mousedown', { bubbles: true }))
  outside.remove()
}

describe('useDropdown', () => {
  afterEach(() => vi.restoreAllMocks())

  it('is closed at first, opens with show() and closes with close()', async () => {
    const w = mount(Host, { attachTo: document.body })
    expect(w.find('.list').exists()).toBe(false)
    await w.get('.show').trigger('click')
    expect(w.find('.list').exists()).toBe(true)
    await w.get('.close').trigger('click')
    expect(w.find('.list').exists()).toBe(false)
    w.unmount()
  })

  it('stays open after a press inside it and closes with a press elsewhere in the page', async () => {
    const w = mount(Host, { attachTo: document.body })
    await w.get('.show').trigger('click')
    await w.get('.option').trigger('mousedown')
    expect(w.find('.list').exists()).toBe(true)
    clickOutside()
    await w.vm.$nextTick()
    expect(w.find('.list').exists()).toBe(false)
    w.unmount()
  })

  it('listens to the page only while it is open', async () => {
    const add = vi.spyOn(document, 'addEventListener')
    const remove = vi.spyOn(document, 'removeEventListener')
    const w = mount(Host, { attachTo: document.body })
    expect(add.mock.calls.filter(([type]) => type === 'mousedown')).toHaveLength(0)
    await w.get('.show').trigger('click')
    const listener = add.mock.calls.find(([type]) => type === 'mousedown')![1]
    await w.get('.close').trigger('click')
    expect(remove).toHaveBeenCalledWith('mousedown', listener)
    w.unmount()
  })

  it('stops listening to the page when the component goes away open', async () => {
    const add = vi.spyOn(document, 'addEventListener')
    const remove = vi.spyOn(document, 'removeEventListener')
    const w = mount(Host, { attachTo: document.body })
    await w.get('.show').trigger('click')
    const listener = add.mock.calls.find(([type]) => type === 'mousedown')![1]
    w.unmount()
    expect(remove).toHaveBeenCalledWith('mousedown', listener)
  })
  describe('Escape', () => {
    /** the list open; `press` types a key on an element and tells what the page hears of it */
    async function opened(parent: HTMLElement = document.body.appendChild(document.createElement('div'))) {
      const w = mount(Host, { attachTo: parent })
      await w.get('.show').trigger('click')
      const press = async (target: Element, key = 'Escape') => {
        const heard = vi.fn()
        target.addEventListener('keydown', heard, { once: true })
        target.dispatchEvent(new KeyboardEvent('keydown', { key, bubbles: true }))
        target.removeEventListener('keydown', heard)
        await w.vm.$nextTick()
        return { open: w.find('.list').exists(), heard: heard.mock.calls.length > 0 }
      }
      return { w, press }
    }
    afterEach(() => document.body.replaceChildren())

    it('closes the list wherever the focus is, and nothing else hears the key', async () => {
      const { w, press } = await opened()
      expect(await press(document.body, 'Enter')).toEqual({ open: true, heard: true })
      expect(await press(document.body)).toEqual({ open: false, heard: false })
      expect(await press(document.body)).toEqual({ open: false, heard: true })
      await w.get('.show').trigger('click')
      expect(await press(w.get('.show').element)).toEqual({ open: false, heard: false })
      w.unmount()
    })

    it('is left to the list that has the focus: its component closes it', async () => {
      const { w, press } = await opened()
      expect(await press(w.get('.option').element)).toEqual({ open: true, heard: true })
      w.unmount()
    })

    it('closes the list from a toast, which has no use for the key, not from another menu', async () => {
      const { w, press } = await opened()
      const floating = document.body.appendChild(document.createElement('div'))
      floating.className = 'floats'
      expect(await press(floating)).toEqual({ open: true, heard: true })
      floating.classList.add('toast')
      expect(await press(floating)).toEqual({ open: false, heard: false })
      w.unmount()
    })

    it('is left to a window above the list, not to the window that holds the list', async () => {
      const dialog = document.body.appendChild(document.createElement('div'))
      dialog.setAttribute('aria-modal', 'true')
      const under = await opened()
      expect(await under.press(dialog)).toEqual({ open: true, heard: true })
      under.w.unmount()

      const held = await opened(dialog.appendChild(document.createElement('div')))
      expect(await held.press(dialog)).toEqual({ open: false, heard: false })
      held.w.unmount()
    })

    it('leaves the list open under a window without the focus, even when another window holds the list', async () => {
      const modal = () => {
        const el = document.createElement('div')
        el.setAttribute('aria-modal', 'true')
        return el
      }
      const holder = document.body.appendChild(modal())
      const { w, press } = await opened(holder.appendChild(document.createElement('div')))
      const above = document.body.appendChild(modal())
      expect(await press(document.body)).toEqual({ open: true, heard: true })
      above.remove()
      expect(await press(document.body)).toEqual({ open: false, heard: false })
      w.unmount()
    })
  })
})
