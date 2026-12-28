/** @module-tag component */
import { flushPromises, mount } from '@vue/test-utils'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import type { Status } from '../../api'
import { alertDialog, confirmDialog, dialog, promptDialog } from '../../dialogs'
import { store } from '../../store'
import DialogHost from './DialogHost.vue'

let host: ReturnType<typeof mount>

beforeEach(() => {
  store.status = { language: 'en' } as Status
  dialog.current = null
  host = mount(DialogHost, { attachTo: document.body })
})

afterEach(() => {
  host.unmount()
})

describe('window of a question', () => {
  it('shows nothing when no question is asked', () => {
    expect(host.find('.backdrop').exists()).toBe(false)
  })

  it('asks for a confirmation, focuses the button of the action and answers yes', async () => {
    const answer = confirmDialog('Delete?', 'The folder will be emptied.', 'Delete')
    await flushPromises()
    expect(host.get('[role="dialog"]').attributes('aria-modal')).toBe('true')
    expect(host.get('h3').text()).toBe('Delete?')
    expect(host.get('p.muted').text()).toBe('The folder will be emptied.')
    expect(host.find('input').exists()).toBe(false)
    const buttons = host.findAll('button')
    expect(buttons.map((b) => [b.text(), b.classes()])).toEqual([
      ['Cancel', []],
      ['Delete', ['primary']],
    ])
    expect(document.activeElement).toBe(buttons[1].element)
    await host.get('form').trigger('submit')
    expect(await answer).toBe(true)
    await flushPromises()
    expect(host.find('.backdrop').exists()).toBe(false)
  })

  it('ignores a second submit that comes before the window closes (Enter pressed twice)', async () => {
    const errors = vi.spyOn(console, 'error').mockImplementation(() => {})
    const answer = confirmDialog('Delete?', '')
    await flushPromises()
    const form = host.get('form').element
    form.dispatchEvent(new Event('submit'))
    form.dispatchEvent(new Event('submit'))
    expect(await answer).toBe(true)
    await flushPromises()
    expect(errors).not.toHaveBeenCalled()
    expect(dialog.current).toBeNull()
  })

  it('gives a dangerous action the red button, without a message, and cancels it in French', async () => {
    store.status = { language: 'fr' } as Status
    const answer = confirmDialog('Force?', '', 'Force', true)
    await flushPromises()
    expect(host.find('p').exists()).toBe(false)
    const [cancel, ok] = host.findAll('button')
    expect(cancel.text()).toBe('Annuler')
    expect(ok.classes()).toEqual(['danger'])
    await cancel.trigger('click')
    expect(await answer).toBe(false)
  })

  it('asks for a text, selects the value offered and returns what is typed', async () => {
    const answer = promptDialog('New folder', 'Its name:', 'Mules', 'Create', 'Name of the folder')
    await flushPromises()
    const input = host.get('input')
    const el = input.element as HTMLInputElement
    expect(el.value).toBe('Mules')
    expect(input.attributes('placeholder')).toBe('Name of the folder')
    expect(document.activeElement).toBe(el)
    expect([el.selectionStart, el.selectionEnd]).toEqual([0, 5])
    await input.setValue('Runes')
    await host.get('form').trigger('submit')
    expect(await answer).toBe('Runes')
  })

  it('cancels with Escape in the field', async () => {
    const answer = promptDialog('New folder', '')
    await flushPromises()
    await host.get('input').trigger('keydown', { key: 'Escape' })
    expect(await answer).toBeNull()
  })

  it('cancels with Escape elsewhere in the window', async () => {
    const answer = confirmDialog('Delete?', '')
    await flushPromises()
    await host.findAll('button')[1].trigger('keydown', { key: 'Escape' })
    expect(await answer).toBe(false)
  })

  it('warns with a single button, which has the focus and closes the window', async () => {
    const answer = alertDialog('Game running', 'Quit the game.')
    await flushPromises()
    expect(host.get('[role="alertdialog"]').attributes('aria-modal')).toBe('true')
    expect(host.get('h3').text()).toBe('Game running')
    expect(host.get('p.muted').text()).toBe('Quit the game.')
    const buttons = host.findAll('button')
    expect(buttons.map((b) => [b.text(), b.classes()])).toEqual([['OK', ['primary']]])
    expect(document.activeElement).toBe(buttons[0].element)
    await host.get('form').trigger('submit')
    await expect(answer).resolves.toBeUndefined()
    await flushPromises()
    expect(host.find('.backdrop').exists()).toBe(false)
  })

  it('writes the question, the text and the field in the body, the buttons in the foot of the form', async () => {
    void promptDialog('New folder', 'Its name:')
    await flushPromises()
    expect(host.find('.dialog-title').exists()).toBe(false)
    const question = host.get('form.dialog > .dialog-body > .question')
    expect([...question.element.children].map((e) => e.tagName)).toEqual(['H3', 'P', 'INPUT'])
    expect(host.findAll('form.dialog > .dialog-foot button').map((b) => b.text())).toEqual(['Cancel', 'OK'])
  })

  it('answers without letting the browser send the form, which would load the page again', async () => {
    const answer = confirmDialog('Delete?', '')
    await flushPromises()
    const submit = new Event('submit', { cancelable: true })
    host.get('form.dialog').element.dispatchEvent(submit)
    expect(submit.defaultPrevented).toBe(true)
    expect(await answer).toBe(true)
  })

  it('is named by its question, which is not in a title strip', async () => {
    void confirmDialog('Delete?', '')
    await flushPromises()
    expect(host.get('[role="dialog"]').attributes('aria-label')).toBe('Delete?')
  })

  it('opens above the other windows', async () => {
    void confirmDialog('Delete?', '')
    await flushPromises()
    expect(host.get('.backdrop').classes()).toContain('above')
  })

  it('focuses the question that replaces another one at once', async () => {
    void confirmDialog('Delete?', '')
    await flushPromises()
    dialog.current!.resolve(null)
    void promptDialog('New folder', '', 'Mules')
    await flushPromises()
    expect(document.activeElement).toBe(host.get('input').element)
  })

  // with the real transition: the window that closes is still in the page when the next one opens
  it('gives the focus back to the button that asked, after a question that replaced another one', async () => {
    host.unmount()
    host = mount(DialogHost, { attachTo: document.body, global: { stubs: { transition: false } } })
    const opener = document.body.appendChild(document.createElement('button'))
    opener.focus()
    void confirmDialog('Delete?', '')
    await flushPromises()
    void promptDialog('New folder', '', 'Mules')
    await flushPromises()
    expect(document.activeElement).toBe(host.get('input').element)
    dialog.current!.resolve(null)
    await flushPromises()
    expect(document.activeElement).toBe(opener)
    opener.remove()
  })

  it('cancels with a click on the veil, not with a click in the window', async () => {
    const answer = confirmDialog('Delete?', '')
    await flushPromises()
    await host.get('form').trigger('mousedown')
    expect(dialog.current).not.toBeNull()
    await host.get('.backdrop').trigger('mousedown')
    expect(await answer).toBe(false)
  })
})
