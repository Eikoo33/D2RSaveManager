import { mount } from '@vue/test-utils'
import { beforeEach, describe, expect, it } from 'vitest'
import type { Status } from '../api'
import { store } from '../store'
import OwnerLink from './OwnerLink.vue'

beforeEach(() => {
  store.status = { language: 'en' } as Status
  store.navigate = null
})

describe('lien vers le propriétaire', () => {
  it("affiche le nom du personnage et ouvre sa fiche au clic, sur l'objet choisi", async () => {
    const link = mount(OwnerLink, { props: { ownerType: 'character', ownerId: 'Mules/Azula', name: 'Azula', itemId: 'i7' } })
    expect(link.text()).toBe('Azula')
    expect(link.attributes('title')).toBe('Open the character sheet')
    await link.trigger('click')
    expect(store.navigate).toEqual({ kind: 'character', id: 'Mules/Azula', itemId: 'i7' })
  })

  it('montre le détail dans le lien et ouvre un coffre partagé avec la touche Entrée', async () => {
    const link = mount(OwnerLink, { props: { ownerType: 'stash', ownerId: 's1', name: 'Coffre', detail: 'Onglet 2' } })
    expect(link.text()).toBe('Coffre · Onglet 2')
    expect(link.attributes('title')).toBe('Open the shared stash')
    await link.trigger('keydown', { key: 'Escape' })
    expect(store.navigate).toBeNull()
    await link.trigger('keydown', { key: 'Enter' })
    expect(store.navigate).toEqual({ kind: 'stash', id: 's1', itemId: undefined })
  })

  it('ne transmet ni le clic ni la touche Entrée à la ligne qui le contient', async () => {
    const row = mount({
      components: { OwnerLink },
      data: () => ({ events: 0 }),
      template: '<div @click="events++" @keydown="events++"><OwnerLink owner-type="character" owner-id="a" name="A" /></div>',
    })
    await row.find('.owner-link').trigger('click')
    await row.find('.owner-link').trigger('keydown', { key: 'Enter' })
    expect(row.vm.events).toBe(0)
    expect(store.navigate).toEqual({ kind: 'character', id: 'a', itemId: undefined })
  })

  it('en simple texte (fiche en lecture seule), montre le nom et le détail sans rien ouvrir', async () => {
    const owner = mount(OwnerLink, {
      props: { ownerType: 'character', ownerId: 'a', name: 'Azula', itemId: 'i7', detail: 'Inventory', plain: true },
    })
    expect(owner.text()).toBe('Azula · Inventory')
    expect(owner.classes()).not.toContain('owner-link')
    for (const name of ['role', 'tabindex', 'title']) expect(owner.attributes(name), name).toBeUndefined()
    await owner.trigger('click')
    await owner.trigger('keydown', { key: 'Enter' })
    expect(store.navigate).toBeNull()
  })
})
