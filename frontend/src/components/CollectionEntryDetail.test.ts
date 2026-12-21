import { mount } from '@vue/test-utils'
import { beforeEach, describe, expect, it } from 'vitest'
import type { CollectionCopy, CollectionEntry, EntryFind, FindOrigin, Status } from '../api'
import { formatDate } from '../i18n'
import { store } from '../store'
import CollectionEntryDetail from './CollectionEntryDetail.vue'
import FolderBadge from './FolderBadge.vue'
import OwnerLink from './OwnerLink.vue'

const originLabels: Record<FindOrigin, string> = { chronicle: 'Chronicle', scan: 'Scan', foundBefore: 'Found before' }

/** exemplaire du dernier scan, chez un personnage actif, sauf ce que `over` change */
function copy(over: Partial<CollectionCopy> = {}): CollectionCopy {
  return {
    itemId: 'i1',
    ownerType: 'character',
    ownerId: 'Azula',
    ownerName: 'Azula',
    ownerClass: 'Sorceress',
    folder: '',
    archived: false,
    location: 'inventory',
    locationLabel: 'Inventory',
    socketedIn: null,
    ...over,
  }
}

const FOUND_AT = Date.UTC(2026, 11, 18, 14, 30)

/** entrée trouvée par un scan et possédée, sauf ce que `over` et `find` changent */
function entry(over: Partial<CollectionEntry> = {}, find: Partial<EntryFind> = {}): CollectionEntry {
  return {
    key: 'unique:0',
    name: 'The Gnasher',
    code: 'hax',
    category: 'weap',
    uniqueId: 0,
    setItemId: null,
    runes: [],
    state: 'owned',
    find: { foundAt: FOUND_AT, origin: 'scan', source: null, novelty: false, ...find },
    copies: [copy()],
    ...over,
  }
}

const mountDetail = (e: CollectionEntry) => mount(CollectionEntryDetail, { props: { entry: e, originLabels } })

/** valeur d'une ligne du détail, par son libellé */
const row = (w: ReturnType<typeof mountDetail>, label: string) =>
  w.findAll('.facts > div').find((d) => d.get('dt').text() === label)?.get('dd').text()

beforeEach(() => {
  store.status = { language: 'en' } as Status
  store.navigate = null
})

describe('détail d’une entrée trouvée de la collection', () => {
  it('donne son nom, la date de la trouvaille et son origine, sans source pour un scan', () => {
    const w = mountDetail(entry())
    expect(w.get('h3').text()).toBe('The Gnasher')
    expect(w.get('h3').classes()).toContain('q-unique')
    expect(row(w, 'Found on')).toBe(formatDate(FOUND_AT))
    expect(row(w, 'Origin')).toBe('Scan')
    expect(row(w, 'Dropped by')).toBeUndefined()
  })

  it('donne la source d’une trouvaille de la Chronique', () => {
    const w = mountDetail(entry({}, { origin: 'chronicle', source: 'Andariel' }))
    expect(row(w, 'Origin')).toBe('Chronicle')
    expect(row(w, 'Dropped by')).toBe('Andariel')
  })

  it('donne l’origine « trouvé avant » d’une reprise de l’existant', () => {
    expect(row(mountDetail(entry({}, { origin: 'foundBefore' })), 'Origin')).toBe('Found before')
  })

  it('liste où est chaque exemplaire : propriétaire, classe, emplacement, dossier d’un archivé', () => {
    const archived = copy({
      itemId: 'i2',
      ownerId: 'Mules/Toto',
      ownerName: 'Toto',
      ownerClass: null,
      folder: 'Mules',
      archived: true,
      locationLabel: 'Personal stash',
    })
    const w = mountDetail(entry({ copies: [copy(), archived] }))
    expect(w.get('.copies-title').text()).toBe('2 copies in the saves')
    const lines = w.findAll('.copies li')
    expect(lines.map((l) => l.getComponent(OwnerLink).text())).toEqual(['Azula · Inventory', 'Toto · Personal stash'])
    expect(lines[0].get('.class').text()).toBe('(Sorceress)')
    expect(lines[0].findComponent(FolderBadge).exists()).toBe(false)
    expect(lines[1].find('.class').exists()).toBe(false)
    expect(lines[1].getComponent(FolderBadge).text()).toBe('Mules')
  })

  it.each([
    ['en', 1, '1 copy in the saves'],
    ['fr', 2, '2 exemplaires dans les sauvegardes'],
  ] as const)('accorde le nombre d’exemplaires en %s : %i', (language, n, text) => {
    store.status!.language = language
    const copies = Array.from({ length: n }, (_, i) => copy({ itemId: `i${i}` }))
    expect(mountDetail(entry({ copies })).get('.copies-title').text()).toBe(text)
  })

  it('dit dans quel objet est serti un exemplaire dans une châsse', () => {
    const w = mountDetail(entry({ copies: [copy({ socketedIn: 'Spirit', locationLabel: 'Equipped — Left hand' })] }))
    expect(w.getComponent(OwnerLink).text()).toBe('Azula · Equipped — Left hand · socketed in Spirit')
  })

  it('regroupe sur une ligne ×n les exemplaires sertis dans le même objet, le titre gardant leur nombre', () => {
    const ber = (itemId: string) =>
      copy({ itemId, ownerName: 'Eikrud', ownerClass: null, locationLabel: 'Mercenary', socketedIn: 'Infinity' })
    const w = mountDetail(entry({ copies: [ber('m1'), copy({ itemId: 'i5' }), ber('m1')] }))
    expect(w.get('.copies-title').text()).toBe('3 copies in the saves')
    const lines = w.findAll('.copies li')
    expect(lines.map((l) => l.text())).toEqual([
      'Eikrud · Mercenary · socketed in Infinity ×2',
      'Azula · Inventory (Sorceress)',
    ])
    expect(lines[1].find('.times').exists()).toBe(false)
  })

  it('ouvre la fiche du propriétaire sur l’objet, au clic sur un exemplaire', async () => {
    const w = mountDetail(entry({ copies: [copy({ ownerType: 'stash', ownerId: 'SharedStash', itemId: 'i9' })] }))
    await w.get('.owner-link').trigger('click')
    expect(store.navigate).toEqual({ kind: 'stash', id: 'SharedStash', itemId: 'i9' })
  })

  it('dit qu’il ne reste aucun exemplaire d’une entrée plus possédée', () => {
    const w = mountDetail(entry({ state: 'notOwned', copies: [] }))
    expect(w.get('.no-copy').text()).toBe('No copy left in the saves.')
    expect(w.find('.copies').exists()).toBe(false)
  })

  it('se ferme par son bouton ✕', async () => {
    const w = mountDetail(entry())
    const close = w.get('button.close')
    expect(close.attributes('aria-label')).toBe('Close')
    await close.trigger('click')
    expect(w.emitted('close')).toHaveLength(1)
  })

  it('suit la langue de l’interface pour ses libellés', () => {
    store.status!.language = 'fr'
    const w = mountDetail(entry({ copies: [copy({ socketedIn: 'Esprit' })] }))
    expect(row(w, 'Trouvé le')).toBe(formatDate(FOUND_AT))
    expect(w.get('.copies-title').text()).toBe('1 exemplaire dans les sauvegardes')
    expect(w.getComponent(OwnerLink).text()).toBe('Azula · Inventory · serti dans Esprit')
  })
})
