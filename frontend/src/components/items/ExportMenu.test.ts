import { enableAutoUnmount, mount } from '@vue/test-utils'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import type { Status } from '../../api'
import { store } from '../../store'
import ButtonIcon from '../common/ButtonIcon.vue'
import ExportMenu from './ExportMenu.vue'
import source from './ExportMenu.vue?raw'

/** menu attached to the document (clicks outside) */
const menu = () => mount(ExportMenu, { attachTo: document.body })
type W = ReturnType<typeof menu>

const trigger = (w: W) => w.get('button.export')
const list = (w: W) => w.find('[role="menu"]')
/** label, address and download attribute of each format offered */
const formats = (w: W) =>
  list(w)
    .findAll('a[role="menuitem"]')
    .map((a) => [a.text(), a.attributes('href'), a.attributes('download')])

enableAutoUnmount(afterEach)

beforeEach(() => {
  store.status = { language: 'en' } as Status
})

describe('export of the inventory', () => {
  it('shows a framed text button, closed, whose tooltip says that the search is ignored', {
    tags: ['component'],
  }, () => {
    const button = trigger(menu())
    expect(button.text()).toBe('Full export')
    expect(button.getComponent(ButtonIcon).props('name')).toBe('exportFile')
    expect(button.classes()).toEqual(['export'])
    expect(button.attributes('title')).toBe('Export the whole inventory, whatever the search')
    expect(button.attributes('aria-haspopup')).toBe('menu')
    expect(button.attributes('aria-expanded')).toBe('false')
    expect(button.attributes('disabled')).toBeUndefined()
  })

  it('offers one download link per format, named by the backend', { tags: ['component'] }, async () => {
    const w = menu()
    expect(list(w).exists()).toBe(false)
    await trigger(w).trigger('click')
    expect(trigger(w).attributes('aria-expanded')).toBe('true')
    expect(formats(w)).toEqual([
      ['CSV (zip)', '/api/items/export?format=csv', ''],
      ['JSON', '/api/items/export?format=json', ''],
      ['Excel (.xlsx)', '/api/items/export?format=xlsx', ''],
    ])
  })

  it('opens upward, over the whole width of its button', { tags: ['integration'] }, () => {
    const list = source.split('\n.options {')[1].split('}')[0]
    expect(list).toContain('bottom: calc(100% + 4px);')
    expect(list).toContain('inset-inline: 0;')
    expect(list).not.toContain('top:')
    expect(source.split('\n.export {')[1].split('}')[0]).toContain('flex: 1;')
  })

  it('closes once the format is chosen, without preventing the navigation that downloads the file', {
    tags: ['component'],
  }, async () => {
    const w = menu()
    await trigger(w).trigger('click')
    const click = new MouseEvent('click', { bubbles: true, cancelable: true })
    list(w).get('a[role="menuitem"]').element.dispatchEvent(click)
    await w.vm.$nextTick()
    expect(click.defaultPrevented).toBe(false)
    expect(list(w).exists()).toBe(false)
    expect(trigger(w).attributes('aria-expanded')).toBe('false')
  })

  it('closes on a second click on the button, on Escape or on a click elsewhere in the page', {
    tags: ['component'],
  }, async () => {
    const w = menu()
    await trigger(w).trigger('click')
    await trigger(w).trigger('click')
    expect(list(w).exists()).toBe(false)

    await trigger(w).trigger('click')
    await w.get('.export-menu').trigger('keydown', { key: 'Enter' })
    expect(list(w).exists()).toBe(true)
    // from a link of the menu, then from the button
    for (const target of ['a[role="menuitem"]', 'button.export']) {
      if (!list(w).exists()) await trigger(w).trigger('click')
      await w.get(target).trigger('keydown', { key: 'Escape' })
      expect(list(w).exists()).toBe(false)
    }

    await trigger(w).trigger('click')
    await list(w).trigger('mousedown')
    expect(list(w).exists()).toBe(true)
    const outside = document.body.appendChild(document.createElement('div'))
    outside.dispatchEvent(new MouseEvent('mousedown', { bubbles: true }))
    await w.vm.$nextTick()
    expect(list(w).exists()).toBe(false)
    outside.remove()
  })

  it('stops listening to the clicks of the page when the menu disappears, open', { tags: ['component'] }, async () => {
    const add = vi.spyOn(document, 'addEventListener')
    const remove = vi.spyOn(document, 'removeEventListener')
    const w = menu()
    await trigger(w).trigger('click')
    const listener = add.mock.calls.find(([type]) => type === 'mousedown')![1]
    w.unmount()
    expect(remove).toHaveBeenCalledWith('mousedown', listener)
  })

  it('speaks the language of the interface', { tags: ['component'] }, async () => {
    store.status = { language: 'fr' } as Status
    const w = menu()
    expect(trigger(w).text()).toBe('Export complet')
    expect(trigger(w).attributes('title')).toBe("Exporter tout l'inventaire, quelle que soit la recherche")
    await trigger(w).trigger('click')
    expect(formats(w).map(([label]) => label)).toEqual(['CSV (zip)', 'JSON', 'Excel (.xlsx)'])
  })
})
