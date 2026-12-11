import { enableAutoUnmount, mount } from '@vue/test-utils'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import type { Status } from '../api'
import { store } from '../store'
import ExportMenu from './ExportMenu.vue'

/** menu attaché au document (clics à l'extérieur) */
const menu = () => mount(ExportMenu, { attachTo: document.body })
type W = ReturnType<typeof menu>

const trigger = (w: W) => w.get('button.export')
const list = (w: W) => w.find('[role="menu"]')
/** libellé, adresse et attribut download de chaque format proposé */
const formats = (w: W) =>
  list(w)
    .findAll('a[role="menuitem"]')
    .map((a) => [a.text(), a.attributes('href'), a.attributes('download')])

enableAutoUnmount(afterEach)

beforeEach(() => {
  store.status = { language: 'en' } as Status
})

describe("export de l'inventaire", () => {
  it("montre un bouton texte encadré, fermé, dont l'info-bulle dit que la recherche est ignorée", () => {
    const button = trigger(menu())
    expect(button.text()).toBe('Full export')
    expect(button.classes()).toEqual(['export'])
    expect(button.attributes('title')).toBe('Export the whole inventory, whatever the search')
    expect(button.attributes('aria-haspopup')).toBe('menu')
    expect(button.attributes('aria-expanded')).toBe('false')
    expect(button.attributes('disabled')).toBeUndefined()
  })

  it('propose sous le bouton un lien de téléchargement par format, nommé par le backend', async () => {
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

  it("se ferme une fois le format choisi, sans empêcher la navigation qui télécharge le fichier", async () => {
    const w = menu()
    await trigger(w).trigger('click')
    const click = new MouseEvent('click', { bubbles: true, cancelable: true })
    list(w).get('a[role="menuitem"]').element.dispatchEvent(click)
    await w.vm.$nextTick()
    expect(click.defaultPrevented).toBe(false)
    expect(list(w).exists()).toBe(false)
    expect(trigger(w).attributes('aria-expanded')).toBe('false')
  })

  it('se ferme par un second clic sur le bouton, par Échap ou par un clic ailleurs dans la page', async () => {
    const w = menu()
    await trigger(w).trigger('click')
    await trigger(w).trigger('click')
    expect(list(w).exists()).toBe(false)

    await trigger(w).trigger('click')
    await w.get('.export-menu').trigger('keydown', { key: 'Enter' })
    expect(list(w).exists()).toBe(true)
    await w.get('.export-menu').trigger('keydown', { key: 'Escape' })
    expect(list(w).exists()).toBe(false)

    await trigger(w).trigger('click')
    await list(w).trigger('mousedown')
    expect(list(w).exists()).toBe(true)
    const outside = document.body.appendChild(document.createElement('div'))
    outside.dispatchEvent(new MouseEvent('mousedown', { bubbles: true }))
    await w.vm.$nextTick()
    expect(list(w).exists()).toBe(false)
    outside.remove()
  })

  it("cesse d'écouter les clics de la page quand le menu disparaît, ouvert", async () => {
    const add = vi.spyOn(document, 'addEventListener')
    const remove = vi.spyOn(document, 'removeEventListener')
    const w = menu()
    await trigger(w).trigger('click')
    const listener = add.mock.calls.find(([type]) => type === 'mousedown')![1]
    w.unmount()
    expect(remove).toHaveBeenCalledWith('mousedown', listener)
  })

  it("parle la langue de l'interface", async () => {
    store.status = { language: 'fr' } as Status
    const w = menu()
    expect(trigger(w).text()).toBe('Export complet')
    expect(trigger(w).attributes('title')).toBe("Exporter tout l'inventaire, quelle que soit la recherche")
    await trigger(w).trigger('click')
    expect(formats(w).map(([label]) => label)).toEqual(['CSV (zip)', 'JSON', 'Excel (.xlsx)'])
  })
})
