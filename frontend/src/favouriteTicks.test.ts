/** @module-tag unit */
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { effectScope, nextTick, shallowRef } from 'vue'
import { api, type FavouriteList, type FavouritesBufferResult, type Status } from './api'
import { GRIP, list, RING, SHAKO, VIEW } from './favourites.fixture'
import { useFavouriteTicks } from './favouriteTicks'
import { store } from './store'

const scope = effectScope()
let shown = shallowRef<FavouriteList | undefined>()
/** ticks of a place that shows this list */
function ticksOf(open?: FavouriteList) {
  shown = shallowRef(open)
  return scope.run(() => useFavouriteTicks(() => shown.value))!
}
type Ticks = ReturnType<typeof ticksOf>
/** ids of the ticked items among those of the fixture */
const ticked = (ticks: Ticks) => [GRIP, SHAKO, RING].filter(ticks.isTicked).map((e) => e.id)

const BUILD = VIEW.lists[0]
const RESULT: FavouritesBufferResult = {
  favourites: VIEW,
  buffer: { entries: [], removed: [], unverified: [] },
  added: ['Venom Grip'],
  alreadyInBuffer: [],
  notFound: [],
  firstCopyOnly: [],
}

beforeEach(() => {
  store.status = { language: 'en', itemLanguage: 'en' } as Status
})
afterEach(() => vi.restoreAllMocks())

describe('ticks of a favourite list', () => {
  it('ticks nothing at the opening, then each item on its own', () => {
    const ticks = ticksOf(BUILD)
    expect(ticks.count.value).toBe(0)
    ticks.toggle(GRIP)
    ticks.toggle(SHAKO)
    expect(ticked(ticks)).toEqual([GRIP.id, SHAKO.id])
    ticks.toggle(GRIP)
    expect(ticked(ticks)).toEqual([SHAKO.id])
    expect(ticks.count.value).toBe(1)
  })

  it('ticks every item found at once, and unticks everything', () => {
    const ticks = ticksOf(BUILD)
    expect(ticks.allTicked.value).toBe(false)
    ticks.tickAll()
    expect(ticked(ticks)).toEqual([GRIP.id, SHAKO.id])
    expect(ticks.allTicked.value).toBe(true)
    ticks.untickAll()
    expect(ticks.count.value).toBe(0)
  })

  it.each([
    ['none is found', list('Lost', [RING])],
    ['the list is empty', list('runes')],
    ['no list is open', undefined],
  ])('has nothing left to tick when %s', (_, open) => {
    expect(ticksOf(open).allTicked.value).toBe(true)
  })

  it('keeps the ticks when the same list is read again, but not those of an item gone or no longer found', async () => {
    const ticks = ticksOf(BUILD)
    ticks.tickAll()
    shown.value = list('Build', [SHAKO, GRIP])
    await nextTick()
    expect(ticked(ticks)).toEqual([GRIP.id, SHAKO.id])
    shown.value = list('Build', [{ ...SHAKO, copies: [] }])
    await nextTick()
    expect(ticks.count.value).toBe(0)
    // found again: its tick does not come back
    shown.value = BUILD
    await nextTick()
    expect(ticks.count.value).toBe(0)
  })

  it.each([
    ['another list opens', list('Sets', [GRIP, SHAKO])],
    ['no list is open any more', undefined],
  ])('unticks everything when %s', async (_, after) => {
    const ticks = ticksOf(BUILD)
    ticks.tickAll()
    shown.value = after
    await nextTick()
    expect(ticks.count.value).toBe(0)
  })

  it('keeps the ticks of each place apart', () => {
    const ticks = ticksOf(BUILD)
    const other = ticksOf(BUILD)
    ticks.toggle(GRIP)
    expect(other.count.value).toBe(0)
  })
})

describe('ticked items put in the buffer', () => {
  it('sends the ticked items in the order of the list, then unticks everything', async () => {
    const put = vi.spyOn(api, 'favouritesToBuffer').mockResolvedValue(RESULT)
    const ticks = ticksOf(BUILD)
    ticks.toggle(SHAKO)
    ticks.toggle(GRIP)
    expect(await ticks.toBuffer()).toMatchObject({ added: ['Venom Grip'] })
    expect(put).toHaveBeenCalledWith('Build', [GRIP.id, SHAKO.id])
    expect(ticks.count.value).toBe(0)
  })

  it('keeps the ticks after a refusal, which is thrown', async () => {
    vi.spyOn(api, 'favouritesToBuffer').mockRejectedValue(new Error('Refused.'))
    const ticks = ticksOf(BUILD)
    ticks.toggle(GRIP)
    await expect(ticks.toBuffer()).rejects.toThrow('Refused.')
    expect(ticked(ticks)).toEqual([GRIP.id])
  })

  it.each([
    ['another list', list('Sets', [GRIP])],
    ['no list', undefined],
  ])('leaves the ticks alone when %s is open at the time of the answer', async (_, after) => {
    let answer = (_: FavouritesBufferResult) => {}
    vi.spyOn(api, 'favouritesToBuffer').mockReturnValue(new Promise((resolve) => (answer = resolve)))
    const ticks = ticksOf(BUILD)
    ticks.toggle(GRIP)
    const sending = ticks.toBuffer()
    shown.value = after
    await nextTick()
    if (after) ticks.toggle(GRIP)
    answer(RESULT)
    await sending
    expect(ticked(ticks)).toEqual(after ? [GRIP.id] : [])
  })
})

describe('texts of the button "Put in the buffer"', () => {
  it.each([
    [
      'en',
      'Put in the buffer',
      'Click the items to put in the buffer.',
      'No item of this list is found in the saves.',
      ['Put in the buffer (1)', 'Puts {n} ticked item in the buffer of the Move sub-tab. The list does not change.'],
      ['Put in the buffer (2)', 'Puts the {n} ticked items in the buffer of the Move sub-tab. The list does not change.'],
    ],
    [
      'fr',
      'Mettre dans le tampon',
      'Cliquez sur les objets à mettre dans le tampon.',
      'Aucun objet de cette liste n’est trouvé dans les sauvegardes.',
      ['Mettre dans le tampon (1)', 'Met {n} objet coché dans le tampon du sous-onglet Déplacer. La liste ne change pas.'],
      [
        'Mettre dans le tampon (2)',
        'Met les {n} objets cochés dans le tampon du sous-onglet Déplacer. La liste ne change pas.',
      ],
    ],
  ])('say how many items go, what to do without a tick, and why nothing can (%s)', (language, bare, click, none, ...counts) => {
    store.status = { language, itemLanguage: 'en' } as Status
    const ticks = ticksOf(BUILD)
    expect([ticks.label.value, ticks.help.value]).toEqual([bare, click])
    for (const [i, [label, help]] of counts.entries()) {
      ticks.toggle([GRIP, SHAKO][i])
      expect([ticks.label.value, ticks.help.value]).toEqual([label, help.replace('{n}', String(i + 1))])
    }
    const lost = ticksOf(list('Lost', [RING]))
    expect([lost.label.value, lost.help.value]).toEqual([bare, none])
  })
})
