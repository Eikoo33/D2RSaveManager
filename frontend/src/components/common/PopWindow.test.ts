import { enableAutoUnmount, mount } from '@vue/test-utils'
import { afterEach, describe, expect, it, vi } from 'vitest'
import { h, nextTick, ref } from 'vue'
import PopWindow from './PopWindow.vue'

// the application and every component, read as text
const sources = import.meta.glob<string>(['../../App.vue', '../**/*.vue'], {
  eager: true,
  query: '?raw',
  import: 'default',
})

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
  it('shows its title, its content, then its buttons, over a veil', { tags: ['component'] }, () => {
    const w = open({ title: 'About' })
    const dialog = w.get('.backdrop > .dialog')
    expect(dialog.attributes('role')).toBe('dialog')
    expect(dialog.attributes('aria-modal')).toBe('true')
    expect(w.get('.dialog > h3.dialog-title').text()).toBe('About')
    expect(w.find('.dialog > .dialog-body > .content').exists()).toBe(true)
    expect(w.get('.dialog > .dialog-foot > .actions').text()).toBe('Close')
  })

  it('is named by its title, each window by its own', { tags: ['component'] }, () => {
    const w = mount(() => [
      h(PopWindow, { width: 500, title: 'Settings' }),
      h(PopWindow, { width: 500, title: 'Import data' }),
    ])
    const names = w.findAll('[role="dialog"]').map((d) => w.get(`[id="${d.attributes('aria-labelledby')}"]`).text())
    expect(names).toEqual(['Settings', 'Import data'])
  })

  it('can have a cross after its title, reached with Tab, which asks to close', { tags: ['component'] }, async () => {
    expect(open({ title: 'About' }).find('.close').exists()).toBe(false)
    const w = open({ title: 'Settings', closable: true })
    const cross = w.get<HTMLButtonElement>('.dialog > .dialog-title + button.ghost.close')
    expect(cross.text()).toBe('✕')
    expect([cross.attributes('aria-label'), cross.attributes('title')]).toEqual(['Close', 'Close'])
    // a window can be a form: the cross does not submit it
    expect(cross.attributes('type')).toBe('button')
    cross.element.focus()
    expect(document.activeElement).toBe(cross.element)
    expect(cross.attributes('tabindex')).toBeUndefined()
    expect(w.emitted('close')).toBeUndefined()
    await cross.trigger('click')
    expect(w.emitted('close')).toHaveLength(1)
  })

  it('has no title strip without a title: the caller gives its name', { tags: ['component'] }, () => {
    const w = open({}, {}, { 'aria-label': 'Delete?' })
    expect(w.find('.dialog-title').exists()).toBe(false)
    expect(w.get('.dialog').attributes('aria-label')).toBe('Delete?')
    expect(w.get('.dialog').attributes('aria-labelledby')).toBeUndefined()
  })

  it('takes the width it is given', { tags: ['component'] }, () => {
    expect(open({ width: 560 }).get<HTMLElement>('.dialog').element.style.getPropertyValue('--pop-w')).toBe('560px')
  })

  it('with a height, takes both sizes and leaves its room to a content that scrolls by itself: no foot', {
    tags: ['component'],
  }, () => {
    const w = open({ width: 900, height: 730 })
    const style = w.get<HTMLElement>('.dialog.sized').element.style
    expect([style.getPropertyValue('--pop-w'), style.getPropertyValue('--pop-h')]).toEqual(['900px', '730px'])
    expect(w.find('.dialog-body > .content').exists()).toBe(true)
    expect(w.find('.dialog-foot').exists()).toBe(false)
    // the other windows have the height of their content
    const other = open()
    expect(other.get('.dialog').classes()).toEqual(['dialog'])
    expect(other.get<HTMLElement>('.dialog').element.style.getPropertyValue('--pop-h')).toBe('')
  })

  it('keeps a tab bar above the content, and a message above the buttons', { tags: ['component'] }, () => {
    const w = open({}, { head: '<nav>Tabs</nav>', message: '<p class="refusal">Refused</p>' })
    expect(w.find('.dialog > nav + .dialog-body').exists()).toBe(true)
    expect(w.find('.dialog-foot > .refusal + .actions').exists()).toBe(true)
  })

  it('closes with Escape or a press on the veil, not with a press in the window', { tags: ['component'] }, async () => {
    const w = open()
    await w.get('.content').trigger('mousedown')
    await w.get('.dialog').trigger('mousedown')
    expect(w.emitted('close')).toBeUndefined()
    await w.get('.content').trigger('keydown', { key: 'Escape' })
    expect(w.emitted('close')).toHaveLength(1)
    await w.get('.backdrop').trigger('mousedown')
    expect(w.emitted('close')).toHaveLength(2)
  })

  it('keeps Escape for itself only when it is inside another window', { tags: ['component'] }, async () => {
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

  it('tells the page that Escape has closed it, and no other key', { tags: ['component'] }, async () => {
    const heard: [string, boolean][] = []
    const listen = (e: KeyboardEvent) => heard.push([e.key, e.defaultPrevented])
    window.addEventListener('keydown', listen)
    const dialog = open().get('.dialog')
    await dialog.trigger('keydown', { key: 'Enter' })
    await dialog.trigger('keydown', { key: 'Escape' })
    window.removeEventListener('keydown', listen)
    expect(heard).toEqual([
      ['Enter', false],
      ['Escape', true],
    ])
  })

  it('focuses the element marked autofocus when it opens, without scrolling', { tags: ['component'] }, () => {
    const focus = vi.spyOn(HTMLElement.prototype, 'focus')
    const w = open()
    expect(document.activeElement).toBe(w.get('button').element)
    expect(focus).toHaveBeenCalledExactlyOnceWith({ preventScroll: true })
  })

  it('selects the text of the field it focuses', { tags: ['component'] }, () => {
    const w = open({}, { default: '<input value="Mules" autofocus>' })
    const field = w.get('input').element
    expect(document.activeElement).toBe(field)
    expect([field.selectionStart, field.selectionEnd]).toEqual([0, 5])
  })

  it('takes the focus itself without an element marked autofocus, without scrolling', { tags: ['component'] }, () => {
    const focus = vi.spyOn(HTMLElement.prototype, 'focus')
    const w = open({}, { foot: '<button>Close</button>' })
    expect(document.activeElement).toBe(w.get('.dialog').element)
    expect(w.get('.dialog').attributes('tabindex')).toBe('-1')
    expect(focus).toHaveBeenCalledExactlyOnceWith({ preventScroll: true })
  })

  it('keeps Tab inside, and gives the focus back when it closes', { tags: ['component'] }, async () => {
    const opener = document.body.appendChild(document.createElement('button'))
    opener.focus()
    const w = open({}, { default: '<input class="first">' })
    await w.get('.actions button').trigger('keydown', { key: 'Tab' })
    expect(document.activeElement).toBe(w.get('.first').element)
    w.unmount()
    expect(document.activeElement).toBe(opener)
    opener.remove()
  })

  it('gives the focus back to the page when it closes with the window opened from it', {
    tags: ['component'],
  }, async () => {
    const opener = document.body.appendChild(document.createElement('button'))
    opener.focus()
    const inner = ref(false)
    const outer = () =>
      h(PopWindow, { width: 500 }, () => [
        h('button', { autofocus: true }),
        inner.value ? h(PopWindow, { width: 500, nested: true }) : null,
      ])
    const w = mount(outer, { attachTo: document.body })
    inner.value = true
    await nextTick()
    expect(document.activeElement).toBe(w.get('.dialog .dialog').element)
    w.unmount()
    expect(document.activeElement).toBe(opener)
    opener.remove()
  })

  it('keeps the focus above the windows opened after it with `above`', { tags: ['component'] }, () => {
    const over = open({ above: true })
    open()
    expect(document.activeElement).toBe(over.get('button').element)
  })

  // the browser moves the focus after a press: on the veil, it would take it from the element that gets it back
  it('does not let a press on the veil move the focus', { tags: ['component'] }, () => {
    const w = open()
    const press = (selector: string) =>
      w.get(selector).element.dispatchEvent(new MouseEvent('mousedown', { bubbles: true, cancelable: true }))
    expect([press('.backdrop'), press('.content')]).toEqual([false, true])
  })

  it('can be a form, that receives the listeners', { tags: ['component'] }, async () => {
    const onSubmit = vi.fn()
    const w = open({ tag: 'form' }, {}, { onSubmit })
    await w.get('form.dialog').trigger('submit')
    expect(onSubmit).toHaveBeenCalledOnce()
  })

  it('can be a warning', { tags: ['component'] }, () => {
    const warning = open({ role: 'alertdialog' }).get('.dialog')
    expect(warning.attributes('role')).toBe('alertdialog')
    expect(warning.attributes('aria-modal')).toBe('true')
  })

  it('is checked against the application and every component, whatever their folder', { tags: ['integration'] }, () => {
    expect(Object.keys(sources).sort()).toEqual(Object.keys(import.meta.glob('../../**/*.vue')).sort())
  })

  it('has a veil that no scoped style of a component around it reaches: they apply to the root of a child', {
    tags: ['integration'],
  }, () => {
    const veil = open({ above: true }).classes()
    const around = Object.entries(sources).filter(
      ([path, text]) => path === '../../App.vue' || text.includes('<PopWindow'),
    )
    expect(around).toHaveLength(8)
    for (const [path, text] of around) {
      const style = text.split('<style scoped>')[1]
      const styled = veil.filter((name) => new RegExp(`\\.${name}(?![\\w-])`).test(style))
      expect([path, styled]).toEqual([path, []])
    }
  })

  it('can fill the height of the page, or open above the other windows', { tags: ['component'] }, () => {
    expect(open().classes()).toEqual(['backdrop'])
    expect(open({ tall: true }).get('.dialog').classes()).toEqual(['dialog', 'tall'])
    expect(open({ above: true }).classes()).toEqual(['backdrop', 'above'])
  })
})
