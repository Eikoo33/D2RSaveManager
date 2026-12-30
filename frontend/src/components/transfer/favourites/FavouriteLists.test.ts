import { enableAutoUnmount, flushPromises, mount } from '@vue/test-utils'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { api, type FavouriteList, type Status } from '../../../api'
import { dialog } from '../../../dialogs'
import { GRIP, list, RING, VIEW } from '../../../favourites.fixture'
import { store } from '../../../store'
import BackButton from '../../common/BackButton.vue'
import ButtonIcon from '../../common/ButtonIcon.vue'
import ItemTypeIcon from '../../common/item-list/ItemTypeIcon.vue'
import FavouriteLists from './FavouriteLists.vue'
import source from './FavouriteLists.vue?raw'
import sidebar from '../../characters/FolderSidebar.vue?raw'

enableAutoUnmount(afterEach)

beforeEach(() => {
  store.status = { language: 'en', itemLanguage: 'en' } as Status
  dialog.current = null
})

/** the item asked: Venom Grip, a unique with its own image */
const GRIP_ITEM = GRIP.copies[0].item

/** the window of the lists of `VIEW`, the first one chosen, not limited to an item */
const lists = () => mount(FavouriteLists, { props: { lists: VIEW.lists, current: VIEW.lists[0] } })
type Wrapper = ReturnType<typeof lists>
const rows = (w: Wrapper) => w.findAll('.lists li')

describe('FavouriteLists, parts of the window', { tags: ['component'] }, () => {
  it('scrolls the lists alone, under the item asked if there is one, the creation of a list in the foot', async () => {
    const w = lists()
    const parts = () => [...w.element.children].map((e) => e.classList[0])
    expect(parts()).toEqual(['window-title', 'window-body', 'window-foot'])
    await w.setProps({ filter: { item: GRIP_ITEM, total: 3 } })
    expect(parts()).toEqual(['window-title', 'item-filter', 'window-body', 'window-foot'])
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

describe('FavouriteLists, numbers of items', { tags: ['component'] }, () => {
  const view = [list('Build', [GRIP, GRIP, RING]), list('Lost', [RING, RING]), list('One', [GRIP]), list('Empty')]
  const counts = (lists: FavouriteList[]) =>
    mount(FavouriteLists, { props: { lists, current: undefined } })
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

describe('FavouriteLists, choice of a list', { tags: ['component'] }, () => {
  it('tells the list clicked, not the one whose tools are clicked', async () => {
    const w = lists()
    await rows(w)[1].get('button.rename').trigger('click')
    await rows(w)[1].get('input.rename-input').trigger('click')
    expect(w.emitted('choose')).toBeUndefined()
    await rows(w)[1].trigger('click')
    expect(w.emitted('choose')).toEqual([['runes']])
  })

  it.each([
    [
      'en',
      'Lists of Venom Grip',
      '2 of 3 lists hold this item.',
      '1 of 3 lists holds this item.',
      'This item is in no list.',
    ],
    [
      'fr',
      'Listes de Venom Grip',
      '2 listes sur 3 contiennent cet objet.',
      '1 liste sur 3 contient cet objet.',
      'Cet objet n’est dans aucune liste.',
    ],
  ])('names above them the asked item, and says how many lists hold it (%s)', async (language, ...texts) => {
    const [title, two, one, none] = texts
    store.status = { language, itemLanguage: 'en' } as Status
    const w = lists()
    const box = () => w.findAll('.item-filter p').map((p) => p.text())
    await w.setProps({ filter: { item: GRIP_ITEM, total: 3 } })
    expect(box()).toEqual([title, two])
    expect(w.get('.item-filter b').text()).toBe('Venom Grip')
    await w.setProps({ lists: VIEW.lists.slice(0, 1) })
    expect(box()).toEqual([title, one])
    await w.setProps({ lists: [] })
    expect(box()).toEqual([title, none])
    expect(w.get('.window-body').text()).toBe('')
  })

  it.each([
    ['en', 'Show every list'],
    ['fr', 'Montrer toutes les listes'],
  ])('asks for every list with the button above the asked item (%s)', async (language, text) => {
    store.status = { language, itemLanguage: 'en' } as Status
    const w = lists()
    await w.setProps({ filter: { item: GRIP_ITEM, total: 3 } })
    const button = w.getComponent(BackButton)
    expect(w.get('.item-filter').element.firstElementChild).toBe(button.element)
    expect(button.text()).toBe(text)
    await button.trigger('click')
    expect(w.emitted('showAll')).toEqual([[]])
  })

  it.each([
    ['its own image', GRIP_ITEM, 'img'],
    ['the pictogram of its category', { ...GRIP_ITEM, code: 'none', uniqueId: null }, 'svg'],
  ])('draws the asked item before its lines, for the eye alone: %s', async (_, item, drawing) => {
    const w = lists()
    await w.setProps({ lists: [], filter: { item, total: 3 } })
    const picture = w.get('.asked-item').getComponent(ItemTypeIcon)
    expect(w.get('.asked-item').element.firstElementChild).toBe(picture.element)
    expect(picture.props('item')).toEqual(item)
    expect(picture.attributes('aria-hidden')).toBe('true')
    expect(picture.find(drawing).exists()).toBe(true)
  })

  it('says under the asked item that there is no list at all', () => {
    const w = mount(FavouriteLists, {
      props: { lists: [], current: undefined, filter: { item: GRIP_ITEM, total: 0 } },
    })
    expect(w.get('.item-filter .holding').text()).toBe('This item is in no list.')
    expect(w.get('.window-body').text()).toBe('No favourite list yet.')
  })
})

describe('FavouriteLists, management of the lists', { tags: ['component'] }, () => {
  it('writes what the field is for above it', () => {
    const label = () => lists().get('.window-foot label')
    expect(label().get('.field-label').text()).toBe('New list')
    expect(label().find('input[type=text]').exists()).toBe(true)
    store.status = { language: 'fr', itemLanguage: 'fr' } as Status
    expect(label().get('.field-label').text()).toBe('Nouvelle liste')
    const create = lists().get('.new-list button')
    expect(create.text()).toBe('Créer')
    expect(create.getComponent(ButtonIcon).props('name')).toBe('add')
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

  it.each([
    ['an unchanged', ' Build '],
    ['an empty', '  '],
  ])('takes the refusal of the renaming away when %s name gives it up', async (_, value) => {
    const rename = vi.spyOn(api, 'renameFavouriteList').mockRejectedValue(new Error('Name already taken.'))
    const w = lists()
    const enter = async (name: string) => {
      await w.get('input.rename-input').setValue(name)
      await w.get('input.rename-input').trigger('keydown', { key: 'Enter' })
      await flushPromises()
    }
    await rows(w)[0].get('button.rename').trigger('click')
    await enter('Runes')
    expect(w.get('.refused').text()).toBe('Name already taken.')
    await enter(value)
    expect(w.find('input.rename-input').exists()).toBe(false)
    expect(w.find('.refused').exists()).toBe(false)
    expect(rename).toHaveBeenCalledTimes(1)
  })

  it('says how to rename, and does it with its button too', async () => {
    const rename = vi.spyOn(api, 'renameFavouriteList').mockResolvedValue(VIEW)
    const w = lists()
    await rows(w)[1].get('button.rename').trigger('click')
    const row = () => rows(w)[1]
    expect(row().text()).toBe('Enter renames, Escape cancels.Rename✕')
    expect(rows(w)[0].find('button.rename').exists()).toBe(true)
    await row().get('input.rename-input').setValue(' Gems ')
    await row().get('button.confirm').trigger('click')
    await flushPromises()
    expect(rename).toHaveBeenCalledExactlyOnceWith('runes', 'Gems')
    expect(w.find('input.rename-input').exists()).toBe(false)
    expect(w.emitted('choose')).toBeUndefined()
  })

  it('says it in French', async () => {
    store.status = { language: 'fr', itemLanguage: 'fr' } as Status
    const w = lists()
    await rows(w)[0].get('button.rename').trigger('click')
    expect(rows(w)[0].text()).toBe('Entrée renomme, Échap annule.Renommer✕')
    expect(rows(w)[0].get('button.cancel').attributes('title')).toBe('Annuler')
  })

  it('puts the cursor in the name to change, selected whole', async () => {
    const w = mount(FavouriteLists, {
      props: { lists: VIEW.lists, current: undefined },
      attachTo: document.body,
    })
    await rows(w)[0].get('button.rename').trigger('click')
    const field = w.get<HTMLInputElement>('input.rename-input').element
    expect(document.activeElement).toBe(field)
    expect([field.selectionStart, field.selectionEnd]).toEqual([0, 'Build'.length])
  })

  it('gives up the renaming with ✕ or with a click elsewhere, not inside, and takes its refusal away', async () => {
    const rename = vi.spyOn(api, 'renameFavouriteList').mockRejectedValue(new Error('Name already taken.'))
    const w = mount(FavouriteLists, {
      props: { lists: VIEW.lists, current: undefined },
      attachTo: document.body,
    })
    const editing = () => w.find('input.rename-input').exists()
    const press = (el: Element) => el.dispatchEvent(new MouseEvent('mousedown', { bubbles: true }))
    await rows(w)[0].get('button.rename').trigger('click')
    await w.get('input.rename-input').setValue('Other')
    await w.get('button.confirm').trigger('click')
    await flushPromises()
    press(w.get('.keys').element)
    await flushPromises()
    expect(editing()).toBe(true)
    expect(w.get('.refused').text()).toBe('Name already taken.')
    press(w.get('.window-title').element)
    await flushPromises()
    expect(editing()).toBe(false)
    expect(w.find('.refused').exists()).toBe(false)
    await rows(w)[0].get('button.rename').trigger('click')
    expect(w.get('button.cancel').classes()).toContain('ghost')
    expect(w.get('button.cancel').attributes('title')).toBe('Cancel')
    await w.get('button.cancel').trigger('click')
    expect(editing()).toBe(false)
    expect(rename).toHaveBeenCalledTimes(1)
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

describe('FavouriteLists, chosen list', () => {
  /** body of a rule of a component; empty when there is none */
  const rule = (component: string, selector: string) => component.split(`\n${selector} {`)[1]?.split('}')[0] ?? ''
  /** declaration of a property in a rule */
  const declared = (body: string, name: string) => new RegExp(`\\s${name}: [^;]+;`).exec(body)?.[0].trim()

  it('has the gold bar of the chosen location, without moving its text', { tags: ['integration'] }, () => {
    const chosen = rule(source, '.lists li.on')
    const location = rule(sidebar, 'li.active:not(.drop)')
    for (const name of ['border-left', 'box-shadow']) {
      expect(declared(chosen, name)).toMatch(/var\(--gold\);$/)
      expect(declared(chosen, name)).toBe(declared(location, name))
    }
    // the border of the frame comes first: it would take the gold away from the left edge
    expect(chosen.indexOf('border-color:')).toBeLessThan(chosen.indexOf('border-left:'))
    expect(chosen).not.toContain('padding')
    expect(rule(source, '.lists li')).toContain('border: 1px solid transparent;')
  })

  it('stays marked while it is renamed, and is the only one marked', { tags: ['component'] }, async () => {
    const w = lists()
    await rows(w)[0].get('button.rename').trigger('click')
    expect(w.findComponent({ name: 'ListRename' }).exists()).toBe(true)
    expect(rows(w).map((li) => li.classes('on'))).toEqual([true, false])
  })
})
