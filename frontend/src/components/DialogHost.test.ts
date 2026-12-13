import { flushPromises, mount } from '@vue/test-utils'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import type { Status } from '../api'
import { alertDialog, confirmDialog, dialog, promptDialog } from '../dialogs'
import { store } from '../store'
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

describe('boîte de dialogue', () => {
  it("n'affiche rien sans demande en cours", () => {
    expect(host.find('.backdrop').exists()).toBe(false)
  })

  it('pose une question de confirmation, met le focus sur le bouton de validation et répond oui', async () => {
    const answer = confirmDialog('Supprimer ?', 'Le dossier sera vidé.', 'Supprimer')
    await flushPromises()
    expect(host.get('[role="dialog"]').attributes('aria-modal')).toBe('true')
    expect(host.get('h3').text()).toBe('Supprimer ?')
    expect(host.get('p.muted').text()).toBe('Le dossier sera vidé.')
    expect(host.find('input').exists()).toBe(false)
    const buttons = host.findAll('button')
    expect(buttons.map((b) => [b.text(), b.classes()])).toEqual([
      ['Cancel', []],
      ['Supprimer', ['primary']],
    ])
    expect(document.activeElement).toBe(buttons[1].element)
    await host.get('form').trigger('submit')
    expect(await answer).toBe(true)
    await flushPromises()
    expect(host.find('.backdrop').exists()).toBe(false)
  })

  it('ignore une seconde validation arrivée avant la fermeture de la boîte (double appui sur Entrée)', async () => {
    const errors = vi.spyOn(console, 'error').mockImplementation(() => {})
    const answer = confirmDialog('Supprimer ?', '')
    await flushPromises()
    const form = host.get('form').element
    form.dispatchEvent(new Event('submit'))
    form.dispatchEvent(new Event('submit'))
    expect(await answer).toBe(true)
    await flushPromises()
    expect(errors).not.toHaveBeenCalled()
    expect(dialog.current).toBeNull()
  })

  it("colore en danger le bouton d'une action risquée, sans message, et l'annule en français", async () => {
    store.status = { language: 'fr' } as Status
    const answer = confirmDialog('Forcer ?', '', 'Forcer', true)
    await flushPromises()
    expect(host.find('p').exists()).toBe(false)
    const [cancel, ok] = host.findAll('button')
    expect(cancel.text()).toBe('Annuler')
    expect(ok.classes()).toEqual(['danger'])
    await cancel.trigger('click')
    expect(await answer).toBe(false)
  })

  it('demande un texte, sélectionne la valeur proposée et renvoie la saisie', async () => {
    const answer = promptDialog('Nouveau dossier', 'Son nom :', 'Mules', 'Créer', 'Nom du dossier')
    await flushPromises()
    const input = host.get('input')
    const el = input.element as HTMLInputElement
    expect(el.value).toBe('Mules')
    expect(input.attributes('placeholder')).toBe('Nom du dossier')
    expect(document.activeElement).toBe(el)
    expect([el.selectionStart, el.selectionEnd]).toEqual([0, 5])
    await input.setValue('Runes')
    await host.get('form').trigger('submit')
    expect(await answer).toBe('Runes')
  })

  it('annule avec la touche Échap dans le champ de saisie', async () => {
    const answer = promptDialog('Nouveau dossier', '')
    await flushPromises()
    await host.get('input').trigger('keydown', { key: 'Escape' })
    expect(await answer).toBeNull()
  })

  it('annule avec la touche Échap ailleurs dans la boîte', async () => {
    const answer = confirmDialog('Supprimer ?', '')
    await flushPromises()
    await host.findAll('button')[1].trigger('keydown', { key: 'Escape' })
    expect(await answer).toBe(false)
  })

  it("avertit avec un seul bouton, qui a le focus et ferme la boîte", async () => {
    const answer = alertDialog('Jeu lancé', 'Quittez le jeu.')
    await flushPromises()
    expect(host.get('[role="alertdialog"]').attributes('aria-modal')).toBe('true')
    expect(host.get('h3').text()).toBe('Jeu lancé')
    expect(host.get('p.muted').text()).toBe('Quittez le jeu.')
    const buttons = host.findAll('button')
    expect(buttons.map((b) => [b.text(), b.classes()])).toEqual([['OK', ['primary']]])
    expect(document.activeElement).toBe(buttons[0].element)
    await host.get('form').trigger('submit')
    await expect(answer).resolves.toBeUndefined()
    await flushPromises()
    expect(host.find('.backdrop').exists()).toBe(false)
  })

  it('annule par un clic sur le fond, mais pas par un clic dans la boîte', async () => {
    const answer = confirmDialog('Supprimer ?', '')
    await flushPromises()
    await host.get('form').trigger('mousedown')
    expect(dialog.current).not.toBeNull()
    await host.get('.backdrop').trigger('mousedown')
    expect(await answer).toBe(false)
  })
})
