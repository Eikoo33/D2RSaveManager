import { enableAutoUnmount, mount } from '@vue/test-utils'
import { afterEach, describe, expect, it, vi } from 'vitest'
import PopWindow from './PopWindow.vue'

// the application and every component, read as text
const sources = import.meta.glob<string>(['../App.vue', './*.vue'], { eager: true, query: '?raw', import: 'default' })

/** opens a window 500 px wide with one button in its foot */
const open = (props: object = {}, slots: object = {}, attrs: Record<string, unknown> = {}) =>
  mount(PopWindow, {
    props: { width: 500, ...props },
    slots: { default: '<p class="content">Text</p>', foot: '<button autofocus>Close</button>', ...slots },
    attrs,
    attachTo: document.body,
  })

enableAutoUnmount(afterEach)

describe('window that opens over a page', () => {
  it('shows its title, its content, then its buttons, over a veil', () => {
    const w = open({ title: 'About' })
    const dialog = w.get('.backdrop > .dialog')
    expect(dialog.attributes('role')).toBe('dialog')
    expect(dialog.attributes('aria-modal')).toBe('true')
    expect(w.get('.dialog > h3.dialog-title').text()).toBe('About')
    expect(w.find('.dialog > .dialog-body > .content').exists()).toBe(true)
    expect(w.get('.dialog > .dialog-foot > .actions').text()).toBe('Close')
  })

  it('has no title strip without a title', () => {
    expect(open().find('.dialog-title').exists()).toBe(false)
  })

  it('takes the width it is given', () => {
    expect(open({ width: 560 }).get<HTMLElement>('.dialog').element.style.getPropertyValue('--pop-w')).toBe('560px')
  })

  it('keeps a tab bar above the content, and a message above the buttons', () => {
    const w = open({}, { head: '<nav>Tabs</nav>', message: '<p class="refusal">Refused</p>' })
    expect(w.find('.dialog > nav + .dialog-body').exists()).toBe(true)
    expect(w.find('.dialog-foot > .refusal + .actions').exists()).toBe(true)
  })

  it('closes with Escape or a press on the veil, not with a press in the window', async () => {
    const w = open()
    await w.get('.content').trigger('mousedown')
    await w.get('.dialog').trigger('mousedown')
    expect(w.emitted('close')).toBeUndefined()
    await w.get('.content').trigger('keydown', { key: 'Escape' })
    expect(w.emitted('close')).toHaveLength(1)
    await w.get('.backdrop').trigger('mousedown')
    expect(w.emitted('close')).toHaveLength(2)
  })

  it('keeps Escape for itself only when it is inside another window', async () => {
    const outer = vi.fn()
    document.body.addEventListener('keydown', outer)
    await open().get('.dialog').trigger('keydown', { key: 'Escape' })
    expect(outer).toHaveBeenCalledOnce()
    const inside = open({ nested: true })
    await inside.get('.dialog').trigger('keydown', { key: 'Escape' })
    document.body.removeEventListener('keydown', outer)
    expect(outer).toHaveBeenCalledOnce()
    expect(inside.emitted('close')).toHaveLength(1)
  })

  it('focuses the element marked autofocus when it opens, without scrolling', () => {
    const focus = vi.spyOn(HTMLElement.prototype, 'focus')
    const w = open()
    expect(document.activeElement).toBe(w.get('button').element)
    expect(focus).toHaveBeenCalledExactlyOnceWith({ preventScroll: true })
  })

  it('selects the text of the field it focuses', () => {
    const w = open({}, { default: '<input value="Mules" autofocus>' })
    const field = w.get('input').element
    expect(document.activeElement).toBe(field)
    expect([field.selectionStart, field.selectionEnd]).toEqual([0, 5])
  })

  it('leaves the focus where it is without an element marked autofocus', () => {
    open({}, { foot: '<button>Close</button>' })
    expect(document.activeElement).toBe(document.body)
  })

  it('can be a form, that receives the listeners', async () => {
    const onSubmit = vi.fn()
    const w = open({ tag: 'form' }, {}, { onSubmit })
    await w.get('form.dialog').trigger('submit')
    expect(onSubmit).toHaveBeenCalledOnce()
  })

  it('can be a warning, or have no role', () => {
    const warning = open({ role: 'alertdialog' }).get('.dialog')
    expect(warning.attributes('role')).toBe('alertdialog')
    expect(warning.attributes('aria-modal')).toBe('true')
    const plain = open({ role: null }).get('.dialog')
    expect(plain.attributes('role')).toBeUndefined()
    expect(plain.attributes('aria-modal')).toBeUndefined()
  })

  it('has a veil that no scoped style of a component around it reaches: they apply to the root of a child', () => {
    const veil = open({ top: true, above: true }).classes()
    const around = Object.entries(sources).filter(
      ([path, text]) => path === '../App.vue' || text.includes('<PopWindow'),
    )
    expect(around).toHaveLength(7)
    for (const [path, text] of around) {
      const style = text.split('<style scoped>')[1]
      const styled = veil.filter((name) => new RegExp(`\\.${name}(?![\\w-])`).test(style))
      expect([path, styled]).toEqual([path, []])
    }
  })

  it('can stay at the top of the page, or open above the other windows', () => {
    expect(open().classes()).toEqual(['backdrop'])
    expect(open({ top: true }).classes()).toEqual(['backdrop', 'at-top'])
    expect(open({ above: true }).classes()).toEqual(['backdrop', 'above'])
  })
})
