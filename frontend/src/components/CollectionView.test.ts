import { mount } from '@vue/test-utils'
import { afterEach, describe, expect, it } from 'vitest'
import type { Status } from '../api'
import { store } from '../store'
import CollectionView from './CollectionView.vue'

afterEach(() => {
  store.status = null
})

describe('CollectionView', () => {
  it('affiche le titre de l’onglet et ce que montre la collection', () => {
    const w = mount(CollectionView)
    expect(w.get('h2').text()).toBe('Collection')
    expect(w.get('.intro').text()).toBe(
      'The collection shows the uniques, set items, runes and runewords found and missing.',
    )
  })

  it("les affiche dans la langue de l'interface", () => {
    store.status = { language: 'fr' } as Status
    const w = mount(CollectionView)
    expect(w.get('h2').text()).toBe('Collection')
    expect(w.get('.intro').text()).toBe(
      'La collection montre les uniques, les objets de set, les runes et les mots runiques trouvés et manquants.',
    )
  })
})
