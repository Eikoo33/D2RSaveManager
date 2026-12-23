import { enableAutoUnmount, flushPromises, mount } from '@vue/test-utils'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { api, type FavouriteList, type Status } from '../api'
import { dialog } from '../dialogs'
import { GRIP, list, RING, VIEW } from '../favourites.fixture'
import { store } from '../store'
import FavouriteLists from './FavouriteLists.vue'

enableAutoUnmount(afterEach)

beforeEach(() => {
  store.status = { language: 'en', itemLanguage: 'en' } as Status
  dialog.current = null
})

/** the window of the lists of `VIEW`, the first one chosen, without a filter */
const lists = () => mount(FavouriteLists, { props: { lists: VIEW.lists, current: VIEW.lists[0], filtered: false } })
type Wrapper = ReturnType<typeof lists>
const rows = (w: Wrapper) => w.findAll('.lists li')

describe('FavouriteLists, parts of the window', () => {
  it('scrolls the lists and their filter alone, the creation of a list in the foot under them', async () => {
    const w = lists()
    await w.setProps({ filtered: true })
    expect([...w.element.children].map((e) => e.classList[0])).toEqual(['window-title', 'window-body', 'window-foot'])
    expect(w.find('.window-body .item-filter').exists()).toBe(true)
    expect(w.find('.window-body .lists').exists()).toBe(true)
    expect(w.find('.window-foot .new-list').exists()).toBe(true)
  })

  it('keeps a refusal in view, between the lists and the foot', async () => {
    vi.spyOn(api, 'createFavouriteList').mockRejectedValue(new Error('Name already taken.'))
    const w = lists()
    await w.get('.new-list input').setValue('Build')
    await w.get('.new-list').trigger('submit')
    await flushPromises()
    expect(w.find('.window-body + .refused + .window-foot').exists()).toBe(true)
  })
})

describe('FavouriteLists, numbers of items', () => {
  const view = [list('Build', [GRIP, GRIP, RING]), list('Lost', [RING, RING]), list('One', [GRIP]), list('Empty')]
  const counts = (lists: FavouriteList[]) =>
    mount(FavouriteLists, { props: { lists, current: undefined, filtered: false } })
      .findAll('.count')
      .map((c) => c.text())

  it('counts the items of each list, and the ones not found when there are some', () => {
    expect(counts(view)).toEqual(['3 items · 1 not found', '2 items · 2 not found', '1 item', '0 items'])
  })

  it('counts them in French', () => {
    store.status = { language: 'fr', itemLanguage: 'fr' } as Status
    expect(counts(view)).toEqual(['3 objets · 1 introuvable', '2 objets · 2 introuvables', '1 objet', '0 objet'])
  })
})

describe('FavouriteLists, choice of a list', () => {
  it('tells the list clicked, not the one whose tools are clicked', async () => {
    const w = lists()
    await rows(w)[1].get('button.rename').trigger('click')
    await rows(w)[1].get('input.rename-input').trigger('click')
    expect(w.emitted('choose')).toBeUndefined()
    await rows(w)[1].trigger('click')
    expect(w.emitted('choose')).toEqual([['runes']])
  })

  it('asks for every list with the ✕ of the filter, shown only under a filter', async () => {
    const w = lists()
    expect(w.find('.item-filter').exists()).toBe(false)
    await w.setProps({ filtered: true })
    await w.get('.item-filter button').trigger('click')
    expect(w.emitted('showAll')).toHaveLength(1)
  })
})

describe('FavouriteLists, management of the lists', () => {
  it('writes what the field is for above it', () => {
    const label = () => lists().get('.window-foot label')
    expect(label().get('.field-label').text()).toBe('New list')
    expect(label().find('input[type=text]').exists()).toBe(true)
    store.status = { language: 'fr', itemLanguage: 'fr' } as Status
    expect(label().get('.field-label').text()).toBe('Nouvelle liste')
    expect(lists().get('.new-list button').text()).toBe('Créer')
  })

  it('creates nothing for an empty name', async () => {
    const create = vi.spyOn(api, 'createFavouriteList')
    const w = lists()
    await w.get('.new-list input').setValue('   ')
    await w.get('.new-list').trigger('submit')
    expect(create).not.toHaveBeenCalled()
  })

  it('shows the refusal of the API under the lists, cleared by the next action', async () => {
    const create = vi
      .spyOn(api, 'createFavouriteList')
      .mockRejectedValueOnce(new Error('A favourite list is already named Build.'))
      .mockResolvedValueOnce(VIEW)
    const w = lists()
    await w.get('.new-list input').setValue('build')
    await w.get('.new-list').trigger('submit')
    await flushPromises()
    expect(w.get('.lists-column .refused.error-text').text()).toBe('A favourite list is already named Build.')
    expect((w.get('.new-list input').element as HTMLInputElement).value).toBe('build')
    expect(w.emitted('follow')).toBeUndefined()
    await w.get('.new-list input').setValue('Other')
    await w.get('.new-list').trigger('submit')
    await flushPromises()
    expect(create).toHaveBeenCalledTimes(2)
    expect(w.find('.refused').exists()).toBe(false)
    expect(w.emitted('follow')).toEqual([['Other']])
  })

  it('gives up the renaming with Escape, or without a change of name, or with an empty name', async () => {
    const rename = vi.spyOn(api, 'renameFavouriteList')
    const w = lists()
    const pen = () => rows(w)[0].get('button.rename')
    await pen().trigger('click')
    await w.get('input.rename-input').trigger('keydown', { key: 'Escape' })
    expect(w.find('input.rename-input').exists()).toBe(false)
    for (const value of [' Build ', '  ']) {
      await pen().trigger('click')
      await w.get('input.rename-input').setValue(value)
      await w.get('input.rename-input').trigger('keydown', { key: 'Enter' })
      expect(w.find('input.rename-input').exists()).toBe(false)
    }
    expect(rename).not.toHaveBeenCalled()
  })

  it('shows the refusal of the renaming and keeps the field open', async () => {
    vi.spyOn(api, 'renameFavouriteList').mockRejectedValue(new Error('A favourite list is already named runes.'))
    const w = lists()
    await rows(w)[0].get('button.rename').trigger('click')
    await w.get('input.rename-input').setValue('Runes')
    await w.get('input.rename-input').trigger('keydown', { key: 'Enter' })
    await flushPromises()
    expect(w.get('.refused.error-text').text()).toBe('A favourite list is already named runes.')
    expect(w.find('input.rename-input').exists()).toBe(true)
  })

  it('deletes nothing without a confirmation, and shows a refusal', async () => {
    const remove = vi
      .spyOn(api, 'deleteFavouriteList')
      .mockRejectedValue(new Error('No favourite list is named Build.'))
    const w = lists()
    await rows(w)[0].get('button.delete').trigger('click')
    dialog.current!.resolve(null)
    await flushPromises()
    expect(remove).not.toHaveBeenCalled()
    await rows(w)[0].get('button.delete').trigger('click')
    dialog.current!.resolve('')
    await flushPromises()
    expect(w.get('.refused.error-text').text()).toBe('No favourite list is named Build.')
    expect(rows(w).map((li) => li.get('.list-name').text() + ' ' + Number.parseInt(li.get('.count').text()))).toEqual([
      'Build 3',
      'runes 0',
    ])
  })
})
