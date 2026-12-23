import { mount } from '@vue/test-utils'
import { beforeEach, describe, expect, it, vi } from 'vitest'
import { ref } from 'vue'
import type { CollectionCopy, CollectionEntry, EntryFind, FindOrigin, Status } from '../api'
import { formatDate } from '../i18n'
import { itemIcon, itemImage } from '../itemIcons'
import { store } from '../store'
import CollectionEntryDetail from './CollectionEntryDetail.vue'
import FolderBadge from './FolderBadge.vue'
import OwnerLink from './OwnerLink.vue'

const originLabels: Record<FindOrigin, string> = { chronicle: 'Chronicle', scan: 'Scan', foundBefore: 'Found before' }

/** copy of the last scan, on an active character, except what `over` changes */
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

/** entry found by a scan and owned, except what `over` and `find` change */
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

/** value of a line of the detail, by its label */
const row = (w: ReturnType<typeof mountDetail>, label: string) =>
  w.findAll('.facts > div').find((d) => d.get('dt').text() === label)?.get('dd').text()

/** translation of the card after a press on its head and a move of (20, 15) */
async function dragged(w: ReturnType<typeof mountDetail>) {
  await w.get('.head').trigger('pointerdown', { button: 0, clientX: 10, clientY: 10 })
  await w.get('.head').trigger('pointermove', { clientX: 30, clientY: 25 })
  return w.get<HTMLElement>('.entry-detail').element.style.transform
}

beforeEach(() => {
  store.status = { language: 'en' } as Status
  store.navigate = null
})

describe('detail of a found entry of the collection', () => {
  it('gives its name, the date of the find and its origin, without a source for a scan', () => {
    const w = mountDetail(entry())
    expect(w.get('h3').text()).toBe('The Gnasher')
    expect(w.get('h3').classes()).toContain('q-unique')
    expect(row(w, 'Found on')).toBe(formatDate(FOUND_AT))
    expect(row(w, 'Origin')).toBe('Scan')
    expect(row(w, 'Dropped by')).toBeUndefined()
  })

  it('draws the picture of the entry before its name', () => {
    const head = mountDetail(entry()).get('.head')
    expect(head.findAll('img').map((i) => i.attributes('src'))).toEqual([itemImage('hax', { uniqueId: 0 })])
    expect(head.get('.pic').element.nextElementSibling).toBe(head.get('h3').element)
  })

  it('draws the runes of a runeword side by side, in order', () => {
    const runes = ['r07', 'r10', 'r09', 'r11']
    const w = mountDetail(entry({ key: 'runeword:spirit', name: 'Spirit', code: null, category: null, runes }))
    expect(w.findAll('.head img').map((i) => i.attributes('src'))).toEqual(runes.map(itemIcon))
  })

  it('gives the source of a find of the Chronicle', () => {
    const w = mountDetail(entry({}, { origin: 'chronicle', source: 'Andariel' }))
    expect(row(w, 'Origin')).toBe('Chronicle')
    expect(row(w, 'Dropped by')).toBe('Andariel')
  })

  it('gives the origin "found before" of what was already there', () => {
    expect(row(mountDetail(entry({}, { origin: 'foundBefore' })), 'Origin')).toBe('Found before')
  })

  it('lists where each copy is: owner, class, place, folder of an archived one', () => {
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
  ] as const)('agrees the number of copies in %s: %i', (language, n, text) => {
    store.status!.language = language
    const copies = Array.from({ length: n }, (_, i) => copy({ itemId: `i${i}` }))
    expect(mountDetail(entry({ copies })).get('.copies-title').text()).toBe(text)
  })

  it('tells in which item a socketed copy is', () => {
    const w = mountDetail(entry({ copies: [copy({ socketedIn: 'Spirit', locationLabel: 'Equipped — Left hand' })] }))
    expect(w.getComponent(OwnerLink).text()).toBe('Azula · Equipped — Left hand · socketed in Spirit')
  })

  it('groups on a line ×n the copies socketed in the same item, the title keeping their number', () => {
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

  it('gives the whole line in the tip of a copy, whose place can be shortened', () => {
    const w = mountDetail(entry({ copies: [copy({ socketedIn: 'Spirit', locationLabel: 'Equipped — Left hand' })] }))
    expect(w.get('.owner-link').attributes('title')).toBe('Azula · Equipped — Left hand · socketed in Spirit')
  })

  it('tells under the copies what a click on a line does', () => {
    const e = entry()
    expect(mountDetail(e).get('.help').text()).toBe('Click a line to open the sheet of its owner on the item.')
    store.status!.language = 'fr'
    expect(mountDetail(e).get('.help').text()).toBe(
      "Cliquez sur une ligne pour ouvrir la fiche de son propriétaire sur l'objet.",
    )
  })

  it('opens the sheet of the owner on the item, on a click on a copy', async () => {
    const w = mountDetail(entry({ copies: [copy({ ownerType: 'stash', ownerId: 'SharedStash', itemId: 'i9' })] }))
    await w.get('.owner-link').trigger('click')
    expect(store.navigate).toEqual({ kind: 'stash', id: 'SharedStash', itemId: 'i9' })
  })

  it('tells that no copy is left of an entry no longer owned', () => {
    const w = mountDetail(entry({ state: 'notOwned', copies: [] }))
    expect(w.get('.no-copy').text()).toBe('No copy left in the saves.')
    expect(w.find('.copies').exists()).toBe(false)
    expect(w.find('.help').exists()).toBe(false)
  })

  it('closes with its ✕ button', async () => {
    const w = mountDetail(entry())
    const close = w.get('button.close')
    expect(close.attributes('aria-label')).toBe('Close')
    await close.trigger('click')
    expect(w.emitted('close')).toHaveLength(1)
  })

  it('follows the language of the interface for its labels', () => {
    store.status!.language = 'fr'
    const w = mountDetail(entry({ copies: [copy({ socketedIn: 'Esprit' })] }))
    expect(row(w, 'Trouvé le')).toBe(formatDate(FOUND_AT))
    expect(w.get('.copies-title').text()).toBe('1 exemplaire dans les sauvegardes')
    expect(w.getComponent(OwnerLink).text()).toBe('Azula · Inventory · serti dans Esprit')
  })

  it('is docked in its page unless told otherwise: square, and its head moves nothing', async () => {
    const w = mountDetail(entry())
    expect(w.get('.entry-detail').classes()).toEqual(['entry-detail'])
    expect(await dragged(w)).toBe('')
  })

  it('has the look of what floats, and moves by its head, when its page makes it float', async () => {
    const w = mount(CollectionEntryDetail, { props: { entry: entry(), originLabels, floating: true } })
    expect(w.get('.entry-detail').classes()).toEqual(['entry-detail', 'floats'])
    expect(w.get('.head').classes()).toContain('grip')
    expect(await dragged(w)).toBe('translate(20px, 15px)')
    expect(w.get('.entry-detail').classes()).toContain('dragging')
  })

  it('is a dialog when it floats, with a pin when its page can pin it, and keeps the move its page gives', async () => {
    const onPin = vi.fn()
    const props = { entry: entry(), originLabels, floating: true, onPin, offset: ref({ x: 5, y: 6 }) }
    const w = mount(CollectionEntryDetail, { props })
    expect(w.get('.entry-detail').attributes('role')).toBe('dialog')
    expect(w.get<HTMLElement>('.entry-detail').element.style.transform).toBe('translate(5px, 6px)')
    const pin = w.get('button.pin')
    expect(pin.attributes('aria-label')).toBe('Pin this card')
    await pin.trigger('click')
    expect(onPin).toHaveBeenCalledOnce()
    await w.setProps({ pinned: true })
    expect(pin.attributes('aria-pressed')).toBe('true')
  })

  it('has no pin and is no dialog when it is docked', () => {
    const w = mount(CollectionEntryDetail, { props: { entry: entry(), originLabels, onPin: () => {} } })
    expect(w.find('button.pin').exists()).toBe(false)
    expect(w.get('.entry-detail').attributes('role')).toBeUndefined()
  })
})
