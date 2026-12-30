/** @module-tag component */
import { enableAutoUnmount, flushPromises, mount, type VueWrapper } from '@vue/test-utils'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { defineComponent } from 'vue'
import {
  api,
  type BufferedItem,
  type BufferView,
  type FavouritesView,
  type GameMode,
  type SpareItems,
  type Status,
} from '../../../api'
import { foundItems } from '../../../foundItems'
import { stubIntersectionObserver } from '../../../intersectionObserver.fixture'
import { moveBuffer } from '../../../moveBuffer'
import { stubResizeObserver } from '../../../resizeObserver.fixture'
import { copy, LONG_SPARE, LOW_RING, MULE_CREST, OLD_CREST, SPARE, STORED, WORN } from '../../../spare.fixture'
import { spareCopies, spareSending } from '../../../spareCopies'
import { store } from '../../../store'
import ButtonIcon from '../../common/ButtonIcon.vue'
import SpareView from './SpareView.vue'

enableAutoUnmount(afterEach)

const ROTW: GameMode = { gameKind: 'rotw', hardcore: false }
const EMPTY: SpareItems = { better: [], spare: [], cells: 0 }
/** the same stored copy is better than the ones of two characters */
const LYDIA = copy({ ...WORN, id: 'worn-2', ownerId: '/Lydia', ownerName: 'Lydia' }, { defense: 120 })
const TWICE: SpareItems = { ...SPARE, better: [SPARE.better[0], { worn: LYDIA, stored: STORED }] }
const buffer = (...ids: string[]): BufferView => ({
  entries: ids.map((itemId) => ({ reference: `r-${itemId}`, itemId }) as BufferedItem),
  removed: [],
  unverified: [],
})

let resize: ReturnType<typeof stubResizeObserver>
beforeEach(() => {
  resize = stubResizeObserver()
  store.status = {
    language: 'en',
    itemLanguage: 'en',
    muleRegex: '^Mule',
    gameMode: ROTW,
    gameModes: [ROTW],
  } as Status
  store.revision++
  Object.assign(store, { toasts: [], navigate: null })
  Object.assign(spareCopies, { lists: null, error: null })
  Object.assign(spareSending, { running: false, outcome: null })
  Object.assign(foundItems, { text: '', ids: null, awaited: false, error: null })
  Object.assign(moveBuffer, { entries: [], unverified: [], notices: [], loadError: null })
  vi.spyOn(api, 'spare').mockResolvedValue(SPARE)
  vi.spyOn(api, 'buffer').mockResolvedValue(buffer())
  vi.spyOn(api, 'favourites').mockResolvedValue({ lists: [] })
})
afterEach(() => {
  vi.useRealTimers()
  vi.unstubAllGlobals()
})

/** the sub-tab in a `KeepAlive`, like the one of Transfer; `shown` false: another sub-tab is shown */
async function open() {
  const w = mount(
    defineComponent({
      components: { SpareView },
      props: { shown: { type: Boolean, default: true } },
      template: '<KeepAlive><SpareView v-if="shown" /></KeepAlive>',
    }),
    { attachTo: document.body },
  )
  await flushPromises()
  return w
}
const texts = (w: Pick<VueWrapper, 'findAll'>, selector: string) => w.findAll(selector).map((e) => e.text())
const rows = (w: VueWrapper, list: 'better' | 'spare') => w.findAll(`.${list}-column .entry`)
/** items of the pairs open, once per pair, then the places of their two copies */
const cards = (w: VueWrapper) => texts(w, '.item-card .card:first-child .tooltip .name')
const owners = (w: VueWrapper) => texts(w, '.item-card .where .owner')
const marked = (w: VueWrapper) => w.findAll('.entry[aria-current="true"]').map((r) => r.get('.place').text())
const putAll = (w: VueWrapper) => w.get<HTMLButtonElement>('.put-all')

describe('SpareView, the two lists', () => {
  it('shows the copies better than what is worn, then the spare ones with the cells they take', async () => {
    const w = await open()
    expect(texts(w, '.window-title')).toEqual(['Upgrades', 'Not as good or the same: 5 cells to free'])
    const [better] = rows(w, 'better')
    expect(better.get('.item-name').text()).toBe('Harlequin Crest')
    expect(better.get('.item-name').classes()).toContain('q-unique')
    expect(better.find('.type-icon').exists()).toBe(true)
    expect(better.get('.place').text()).toBe('Shared stash · Tab 1')
    expect(texts(better, '.spare-values > *')).toEqual([
      'Worn',
      'Defense: 102 Eikar · Equipped — Head',
      'This one',
      'Defense: 141',
    ])
    expect(better.find('.cells').exists()).toBe(false)
    const [crest, ring] = rows(w, 'spare')
    expect(texts(crest, '.place, .cells')).toEqual(['MuleOne (Old) · Personal stash', '4 cells'])
    expect(texts(crest, '.spare-values > *')).toEqual(['Kept', 'same values Shared stash · Tab 1'])
    expect(texts(ring, '.place, .cells')).toEqual(['Shared stash · Tab 1', '1 cell'])
    expect(texts(ring, '.spare-values > *')).toEqual([
      'This one',
      '+59 to Attack Rating',
      'Kept',
      '+75 to Attack Rating Lydia · Personal stash',
    ])
  })

  it('gives no number of cells for a copy worn by a mule, whose owner opens on it', async () => {
    const spare = [{ copy: MULE_CREST, kept: STORED, cells: 0 }, SPARE.spare[1]]
    vi.mocked(api.spare).mockResolvedValue({ better: [], spare, cells: 1 })
    const w = await open()
    expect(texts(w, '.window-title')[1]).toBe('Not as good or the same: 1 cell to free')
    const [crest, ring] = rows(w, 'spare')
    expect(texts(crest, '.place, .cells')).toEqual(['MuleTwo · Equipped — Head'])
    expect(texts(ring, '.cells')).toEqual(['1 cell'])
    expect(crest.find('.buffer-toggle').exists()).toBe(true)
    await crest.get('.place [role="link"]').trigger('click')
    expect(store.navigate).toEqual({ kind: 'character', id: '/MuleTwo', itemId: 'crest-mule' })
  })

  it('shows a better copy that a mule wears like a stored one', async () => {
    vi.mocked(api.spare).mockResolvedValue({ ...EMPTY, better: [{ worn: WORN, stored: MULE_CREST }] })
    const [better] = rows(await open(), 'better')
    expect(better.get('.place').text()).toBe('MuleTwo · Equipped — Head')
    expect(texts(better, '.spare-values > *')[1]).toBe('Defense: 102 Eikar · Equipped — Head')
    expect(better.find('.buffer-toggle').exists()).toBe(true)
  })

  it('has on its button the icon of every "Put in the buffer"', async () => {
    const icon = (await open()).get('.put-all').getComponent(ButtonIcon)
    expect(icon.props('name')).toBe('buffer')
  })

  it('has a title without a number when the spare copies take no cell, and still puts them in the buffer', async () => {
    const spare = [{ copy: MULE_CREST, kept: STORED, cells: 0 }]
    vi.mocked(api.spare).mockResolvedValue({ better: [], spare, cells: 0 })
    const add = vi.spyOn(api, 'addToBuffer').mockResolvedValue(buffer('crest-mule'))
    const w = await open()
    expect(texts(w, '.window-title')[1]).toBe('Not as good or the same')
    await putAll(w).trigger('click')
    await flushPromises()
    expect(add.mock.calls).toEqual([['crest-mule']])
    expect(texts(w, '.spare-outcome p')).toEqual(['1 item put in the buffer.'])
    store.status = { ...store.status!, language: 'fr' }
    await flushPromises()
    expect(texts(w, '.window-title')[1]).toBe('Moins bons ou pareils')
  })

  it('opens the owner of each copy of a row, on the copy', async () => {
    const [, ring] = rows(await open(), 'spare')
    const [own, kept] = ring.findAll('[role="link"]')
    await own.trigger('click')
    expect(store.navigate).toEqual({ kind: 'stash', id: '/Shared.d2i', itemId: 'ring-low' })
    await kept.trigger('click')
    expect(store.navigate).toEqual({ kind: 'character', id: '/Lydia', itemId: 'ring-best' })
  })

  it('says that there is nothing to sort out, once the lists are read', async () => {
    let answer = (_: SpareItems) => {}
    vi.mocked(api.spare).mockReturnValue(new Promise((resolve) => (answer = resolve)))
    const w = await open()
    expect(texts(w, '.empty')).toEqual(['Loading…', 'Loading…'])
    expect(putAll(w).element.disabled).toBe(true)
    answer(EMPTY)
    await flushPromises()
    expect(texts(w, '.window-title')).toEqual(['Upgrades', 'Not as good or the same'])
    expect(texts(w, '.empty')).toEqual([
      'No upgrade: no stored copy is better than the one worn.',
      'Nothing to sort out: every copy is worth keeping.',
    ])
    expect(putAll(w).element.disabled).toBe(true)
    store.status = { ...store.status!, gameModes: [] }
    await flushPromises()
    const noSave = 'No save in Reign of the Warlock, Softcore.'
    expect(texts(w, '.empty')).toEqual([noSave, noSave])
  })

  it('gives the reason of a failed reading above the rows already read', async () => {
    vi.mocked(api.spare).mockRejectedValueOnce(new Error('Unreadable'))
    const w = await open()
    expect(texts(w, '.error-text')).toEqual(['Unreadable'])
    expect(texts(w, '.empty')).toEqual([])
    store.status = { ...store.status! }
    await flushPromises()
    expect(texts(w, '.error-text')).toEqual([])
    vi.mocked(api.spare).mockRejectedValueOnce(new Error('Unreadable'))
    store.revision++
    await flushPromises()
    expect(texts(w, '.error-text')).toEqual(['Unreadable'])
    expect(rows(w, 'spare')).toHaveLength(2)
  })
})

describe('SpareView, colours of the row', () => {
  /** tone of each label and of its values */
  const tones = (row: ReturnType<typeof rows>[number]) =>
    row.findAll('.spare-values > *').map((e) => [e.text().split(' ')[0], e.classes().join(' ')])

  it('gives each copy of a row the word and the colour of its card', async () => {
    const w = await open()
    expect(tones(rows(w, 'better')[0])).toEqual([
      ['Worn', 'worse'],
      ['Defense:', 'worse'],
      ['This', 'better'],
      ['Defense:', 'better'],
    ])
    const [crest, ring] = rows(w, 'spare')
    expect(tones(crest)).toEqual([
      ['Kept', 'better'],
      ['same', 'better'],
    ])
    expect(tones(ring).map(([, tone]) => tone)).toEqual(['worse', 'worse', 'better', 'better'])
    for (const row of [rows(w, 'better')[0], ring]) {
      await row.trigger('mouseenter')
      expect(texts(w, '.item-card .band-title')).toEqual(texts(row, 'dt'))
    }
  })
})

describe('SpareView, buffer', () => {
  it('has the button of the buffer on every row', async () => {
    const add = vi.spyOn(api, 'addToBuffer').mockResolvedValue(buffer('stored'))
    const w = await open()
    expect(w.findAll('.entry .buffer-toggle')).toHaveLength(3)
    await rows(w, 'better')[0].get('.buffer-toggle').trigger('click')
    await flushPromises()
    expect(add.mock.calls).toEqual([['stored']])
    expect(rows(w, 'better')[0].get('.buffer-toggle').attributes('aria-pressed')).toBe('true')
  })

  it('takes every spare copy with one button, disabled meanwhile, and tells the result above it', async () => {
    let answer = (_: BufferView) => {}
    vi.spyOn(api, 'addToBuffer')
      .mockReturnValueOnce(new Promise((resolve) => (answer = resolve)))
      .mockResolvedValueOnce(buffer('crest-old', 'ring-low'))
    const w = await open()
    expect(w.get('.window-foot .help').text()).toBe(
      'The buffer is in the Move sub-tab. Nothing moves before you drop an item there.',
    )
    expect(putAll(w).text()).toBe('Put all in the buffer')
    await putAll(w).trigger('click')
    expect([putAll(w).text(), putAll(w).element.disabled]).toEqual(['Putting in the buffer…', true])
    answer(buffer('crest-old'))
    await flushPromises()
    expect(putAll(w).element.disabled).toBe(false)
    expect(texts(w, '.spare-column .spare-outcome p')).toEqual(['2 items put in the buffer.'])
    await w.get('.spare-outcome button').trigger('click')
    expect(w.find('.spare-outcome').exists()).toBe(false)
  })
})

describe('SpareView, long lists', () => {
  it('draws the first rows of each window, then the next ones on the way down', async () => {
    const end = stubIntersectionObserver()
    vi.mocked(api.spare).mockResolvedValue(LONG_SPARE)
    const w = await open()
    const drawn = () => [rows(w, 'better').length, rows(w, 'spare').length]
    expect(drawn()).toEqual([20, 20])
    expect(texts(w, '.window-title')[1]).toBe('Not as good or the same: 200 cells to free')
    for (const length of [40, 50]) {
      end.seen()
      await flushPromises()
      expect(drawn()).toEqual([length, length])
    }
  })
})

describe('SpareView, search', () => {
  const type = async (w: VueWrapper, text: string) => {
    vi.useFakeTimers()
    await w.get('input[type="search"]').setValue(text)
    await vi.advanceTimersByTimeAsync(220)
  }

  it('filters both windows, the title and the button', async () => {
    const itemIds = vi.spyOn(api, 'itemIds').mockResolvedValue([LOW_RING.id])
    const add = vi.spyOn(api, 'addToBuffer').mockResolvedValue(buffer('ring-low'))
    const w = await open()
    expect(w.get('input').attributes()).toMatchObject({
      placeholder: 'Search an item, a property…',
      'aria-label': 'Search',
    })
    await type(w, 'nagel')
    expect(itemIds.mock.calls).toEqual([['nagel']])
    expect(rows(w, 'spare').map((r) => r.get('.item-name').text())).toEqual(['Nagelring'])
    expect(texts(w, '.better-column .empty')).toEqual(['No item matches the search.'])
    expect(texts(w, '.window-title')).toEqual(['Upgrades', 'Not as good or the same: 1 cell to free'])
    expect(putAll(w).text()).toBe('Put 1 copy in the buffer')
    await putAll(w).trigger('click')
    await flushPromises()
    expect(add.mock.calls).toEqual([['ring-low']])
    await w.get('input').setValue('')
    expect([rows(w, 'spare').length, rows(w, 'better').length]).toEqual([2, 1])
  })

  it('says that nothing matches, with nothing to send, and starts the rows of another text from the top', async () => {
    vi.spyOn(api, 'itemIds').mockResolvedValue([])
    const w = await open()
    const bodies = () => w.findAll('.window-body').map((body) => body.element)
    const before = bodies()
    await type(w, 'zzz')
    expect(texts(w, '.empty')).toEqual(['No item matches the search.', 'No item matches the search.'])
    expect(putAll(w).element.disabled).toBe(true)
    expect(bodies().some((body) => before.includes(body))).toBe(false)
    store.status = { ...store.status!, gameModes: [] }
    vi.mocked(api.spare).mockResolvedValue(EMPTY)
    store.revision++
    await flushPromises()
    expect(texts(w, '.empty')[0]).toBe('No save in Reign of the Warlock, Softcore.')
  })

  it('gives the reason of a failure once, above the rows, which stay', async () => {
    vi.spyOn(api, 'itemIds').mockRejectedValue(new Error('Unreadable'))
    const w = await open()
    await type(w, 'nagel')
    expect(texts(w, '.error-text')).toEqual(['Unreadable'])
    expect(rows(w, 'spare')).toHaveLength(2)
    vi.mocked(api.spare).mockRejectedValue(new Error('Unreadable'))
    store.revision++
    await flushPromises()
    expect(texts(w, '.error-text')).toEqual(['Unreadable'])
  })

  it('closes the card of a row that the text leaves out', async () => {
    vi.spyOn(api, 'itemIds').mockResolvedValue([LOW_RING.id])
    const w = await open()
    await rows(w, 'spare')[0].trigger('mouseenter')
    await type(w, 'nagel')
    expect(cards(w)).toEqual([])
    await rows(w, 'spare')[0].trigger('mouseenter')
    expect(cards(w)).toEqual(['Nagelring'])
  })
})

describe('SpareView, floating cards', () => {
  it('opens the cards of the two copies of the row hovered, and marks its row', async () => {
    const w = await open()
    await rows(w, 'spare')[1].trigger('mouseenter')
    expect(cards(w)).toEqual(['Nagelring'])
    expect(owners(w)).toEqual(['Shared stash', 'Lydia'])
    expect(texts(w, '.item-card .band')).toEqual(['This onenot as good', 'Keptthe best one'])
    expect(marked(w)).toEqual(['Shared stash · Tab 1'])
    await rows(w, 'better')[0].trigger('mouseenter')
    expect(cards(w)).toEqual(['Harlequin Crest'])
    expect(owners(w)).toEqual(['Eikar', 'Shared stash'])
    expect(texts(w, '.item-card .band')).toEqual(['Worn', 'This onebetter'])
    expect(marked(w)).toEqual(['Shared stash · Tab 1'])
  })

  // the stored copy of both rows is the same: the pair is known by its two copies
  it('opens the pair of the row hovered when another row shows the same copy', async () => {
    vi.mocked(api.spare).mockResolvedValue(TWICE)
    const w = await open()
    await rows(w, 'better')[0].trigger('mouseenter')
    await rows(w, 'better')[1].trigger('mouseenter')
    expect(owners(w)).toEqual(['Lydia', 'Shared stash'])
    expect(rows(w, 'better').map((row) => row.classes('shown'))).toEqual([false, true])
  })

  it('reads the favourite lists, which show under the card of their copy', async () => {
    const lists = [{ name: 'Build', entries: [{ id: 'r', copies: [{ id: 'ring-best' }] }] }]
    vi.mocked(api.favourites).mockResolvedValue({ lists } as unknown as FavouritesView)
    const w = await open()
    await rows(w, 'spare')[1].trigger('mouseenter')
    const names = w.findAll('.item-card .card').map((card) => texts(card, '.item-favourite-lists li'))
    expect(names).toEqual([[], ['★Build1 item']])
  })

  it('folds, pins and closes a pair as a whole', async () => {
    const w = await open()
    await rows(w, 'spare')[1].trigger('mouseenter')
    const tool = (name: string) => w.get(`.item-card .tools ${name}`)
    expect(w.findAll('.item-card .tools')).toHaveLength(1)
    await tool('.fold-card').trigger('click')
    expect(w.find('.item-card .props').exists()).toBe(false)
    await tool('.pin').trigger('click')
    await rows(w, 'spare')[0].trigger('mouseenter')
    expect(cards(w)).toEqual(['Nagelring', OLD_CREST.item.name])
    await tool('.close').trigger('click')
    expect(cards(w)).toEqual([OLD_CREST.item.name])
  })

  // the row that opens it, not the first one with the same copy
  it('opens the card beside the row hovered when two rows have the same copy', async () => {
    vi.mocked(api.spare).mockResolvedValue(TWICE)
    vi.stubGlobal('innerWidth', 1440)
    vi.stubGlobal('innerHeight', 900)
    vi.spyOn(Element.prototype, 'getBoundingClientRect').mockImplementation(function (this: Element) {
      if (this.matches('.item-pair')) return new DOMRect(0, 0, 610, 100)
      if (this.matches('.spare-view')) return new DOMRect(0, 100, 1440, 800)
      if (!this.matches('.better-column .entry')) return new DOMRect()
      const i = [...this.parentElement!.children].indexOf(this)
      return new DOMRect(10, 200 + 100 * i, 500, 80)
    })
    const w = await open()
    await rows(w, 'better')[1].trigger('mouseenter')
    await flushPromises()
    expect(w.get<HTMLElement>('.item-card').element.style.top).toBe('200px')
  })

  it('closes the card when its copy is no longer in the lists, or when a list scrolls', async () => {
    const w = await open()
    await rows(w, 'spare')[1].trigger('mouseenter')
    vi.mocked(api.spare).mockResolvedValue({ ...SPARE, spare: [SPARE.spare[0]] })
    store.revision++
    await flushPromises()
    expect(cards(w)).toEqual([])
    await rows(w, 'better')[0].trigger('mouseenter')
    vi.mocked(api.spare).mockResolvedValue({ ...SPARE, better: [] })
    store.revision++
    await flushPromises()
    expect(cards(w)).toEqual([])
    await rows(w, 'spare')[0].trigger('mouseenter')
    expect(cards(w)).toEqual([OLD_CREST.item.name])
    w.get('.spare-column .window-body').element.dispatchEvent(new Event('scroll'))
    await flushPromises()
    expect(cards(w)).toEqual([])
  })

  it('leaves with the sub-tab and comes back with it; its observer stops with the view', async () => {
    const w = await open()
    await rows(w, 'spare')[1].trigger('mouseenter')
    const layout = w.get('.layout').element
    expect(resize.isObserved(layout)).toBe(true)
    await w.setProps({ shown: false })
    expect(document.querySelector('.item-card')).toBeNull()
    await w.setProps({ shown: true })
    expect(cards(w)).toEqual(['Nagelring'])
    w.unmount()
    expect(resize.isObserved(layout)).toBe(false)
  })
})

describe('SpareView in French', () => {
  it('has its texts', async () => {
    store.status = { ...store.status!, language: 'fr', itemLanguage: 'fr' }
    const w = await open()
    expect(texts(w, '.window-title')).toEqual(['Améliorations', 'Moins bons ou pareils : 5 cases à libérer'])
    expect(putAll(w).text()).toBe('Tout mettre dans le tampon')
    await rows(w, 'spare')[1].trigger('mouseenter')
    expect(texts(w, '.item-card .band > span')).toEqual(['Celui-ci', 'moins bon', 'Gardé', 'le meilleur'])
    vi.mocked(api.spare).mockResolvedValue(EMPTY)
    store.revision++
    await flushPromises()
    expect(texts(w, '.empty')).toEqual([
      "Aucune amélioration : aucun exemplaire rangé n'est meilleur que celui qui est porté.",
      'Rien à trier : tous vos exemplaires sont à garder.',
    ])
  })
})
