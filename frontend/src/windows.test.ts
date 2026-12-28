/** @module-tag component */
import { flushPromises, mount, type VueWrapper } from '@vue/test-utils'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import type { Component } from 'vue'
import { api, type FavouriteItem, type Status } from './api'
import BackupView from './components/backups/BackupView.vue'
import CharactersView from './components/characters/CharactersView.vue'
import CollectionView from './components/collection/CollectionView.vue'
import FavouritesView from './components/transfer/favourites/FavouritesView.vue'
import SpareView from './components/transfer/spare/SpareView.vue'
import ItemsView from './components/items/ItemsView.vue'
import MoveView from './components/transfer/move/MoveView.vue'
import ScansView from './components/scans/ScansView.vue'
import { favourites } from './favourites'
import { store } from './store'

/**
 * Windows of each tab: the gold frame (class `window`) belongs to the columns and the big blocks of the page, never to
 * what they hold. A window shows its title in a strip when its column has a title.
 */

let wrapper: VueWrapper | undefined

/** the view of a tab, while every reading is pending */
const show = (view: Component) => (wrapper = mount(view, { attachTo: document.body }))

/** the windows of a view, in the order of the page: the name of the block if it has one, then the title of its strip */
const windows = (w: VueWrapper) =>
  w
    .findAll('.window')
    .map((f) => [
      f.classes().find((c) => c !== 'window'),
      f.find('.window-title, .title-strip :is(h2, h3, .panel-title)').exists()
        ? f.get('.window-title, .title-strip :is(h2, h3, .panel-title)').text()
        : null,
    ])

beforeEach(() => {
  store.status = {
    language: 'en',
    muleRegex: '',
    gameMode: { gameKind: 'rotw', hardcore: false },
    gameModes: [{ gameKind: 'rotw', hardcore: false }],
  } as Status
  localStorage.clear()
  for (const name of Object.keys(api) as (keyof typeof api)[]) {
    if (typeof api[name] === 'function') vi.spyOn(api, name as 'status').mockReturnValue(new Promise(() => {}))
  }
})

afterEach(() => {
  wrapper?.unmount()
  wrapper = undefined
  favourites.lists = []
  store.status = null
  vi.restoreAllMocks()
})

describe('windows of the tabs', () => {
  it('frames the locations and the list of the Characters tab', () => {
    expect(windows(show(CharactersView))).toEqual([
      ['sidebar', 'Locations'],
      ['main', 'Characters'],
    ])
  })

  it('frames the search and the results of the Items tab', () => {
    expect(windows(show(ItemsView))).toEqual([
      ['filters-window', 'Search'],
      ['results', 'Items'],
    ])
  })

  it('frames the collections, the wall and the statistics of the Collection tab', () => {
    expect(windows(show(CollectionView))).toEqual([
      ['collections', 'Collections'],
      ['wall-window', 'Global collection'],
      ['statistics', 'Statistics'],
    ])
  })

  it('frames the scans, with their state and their history, and their settings', () => {
    expect(windows(show(ScansView))).toEqual([
      [undefined, 'Scans of the saves'],
      ['settings', 'Settings'],
    ])
  })

  it('frames the state of the backups, the backups to restore, their history and their settings', () => {
    expect(windows(show(BackupView))).toEqual([
      ['state', 'Backup of the saves'],
      ['restore', 'Restore'],
      ['history', 'History'],
      ['settings', 'Settings'],
    ])
  })

  it('frames the buffer, the favourites and the two owners of the Transfer tab, not the card of an item', () => {
    expect(windows(show(MoveView))).toEqual([
      ['owner-panel', null],
      ['buffer-panel', 'Buffer (0)'],
      ['owner-panel', null],
      ['favourites-panel', 'Favourites'],
    ])
  })

  it('frames the lists, the open list and the search of the favourites, not the card of an item', async () => {
    const w = show(FavouritesView)
    expect(windows(w)).toEqual([
      ['lists-column', 'Favourite lists'],
      ['entries-column', 'Favourite list'],
      ['add-items', 'Add items'],
    ])
    favourites.lists = [{ name: 'Build', entries: [] as FavouriteItem[] }]
    await flushPromises()
    expect(windows(w)).toEqual([
      ['lists-column', 'Favourite lists'],
      ['entries-column', 'Build'],
      ['add-items', 'Add items · to Build'],
    ])
  })

  it('frames the two lists of the spare copies, not the card of an item', () => {
    expect(windows(show(SpareView))).toEqual([
      ['better-column', 'Better than what is worn'],
      ['spare-column', 'Spare copies'],
    ])
  })

  // class `side`: worn metal instead of stone (textures.css)
  it('marks the side windows: the places, the lists, the search, and what is around the wall of the Collection', () => {
    const sides = (view: Component) => {
      const w = show(view)
      const names = w.findAll('.window.side').map((f) => f.classes()[0])
      w.unmount()
      return names
    }
    expect(sides(CharactersView)).toEqual(['sidebar', 'main'])
    expect(sides(ItemsView)).toEqual(['filters-window'])
    expect(sides(CollectionView)).toEqual(['collections', 'statistics'])
    expect(sides(FavouritesView)).toEqual(['lists-column', 'add-items'])
    for (const view of [BackupView, ScansView, MoveView, SpareView]) expect(sides(view)).toEqual([])
  })

  it('never puts a window inside a window', async () => {
    for (const view of [CharactersView, ItemsView, CollectionView, BackupView, ScansView, MoveView, FavouritesView, SpareView]) {
      const w = show(view)
      expect(w.find('.window .window').exists()).toBe(false)
      w.unmount()
    }
  })
})
