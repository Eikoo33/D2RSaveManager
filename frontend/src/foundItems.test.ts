/** @module-tag component */
import { enableAutoUnmount, flushPromises, mount } from '@vue/test-utils'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { defineComponent, h, KeepAlive, ref } from 'vue'
import { api, type Status } from './api'
import { emptyText, followFoundItems, foundItems, isFound } from './foundItems'
import { store } from './store'

enableAutoUnmount(afterEach)

const text = ref('')
const View = defineComponent({ setup: () => (followFoundItems(() => text.value), () => h('p')) })
/** a view shows a list with this text in its field */
async function open(q = '') {
  text.value = q
  const w = mount(View)
  await flushPromises()
  return w
}
/** the user types this text, then waits */
async function type(q: string, wait = 220) {
  text.value = q
  await vi.advanceTimersByTimeAsync(wait)
}
const asked = () => vi.mocked(api.itemIds).mock.calls.map(([q]) => q)
/** which of three items the list shows */
const shown = () => ['a', 'b', 'c'].filter(isFound)
/** an answer of the API given by hand */
function late() {
  let answer = (_: string[]) => {}
  let fail = (_: Error) => {}
  vi.mocked(api.itemIds).mockReturnValueOnce(new Promise((resolve, reject) => ([answer, fail] = [resolve, reject])))
  return { answer: (ids: string[]) => answer(ids), fail: (e: Error) => fail(e) }
}

beforeEach(() => {
  vi.useFakeTimers()
  store.status = { language: 'en', itemLanguage: 'en' } as Status
  store.revision++
  Object.assign(foundItems, { text: '', ids: null, awaited: false, error: null })
  vi.spyOn(api, 'itemIds').mockResolvedValue(['a', 'b'])
})

describe('items found for the text of a list', () => {
  it('are all of them without a text, and nothing is asked', async () => {
    await open('  ')
    await type(' ')
    expect(shown()).toEqual(['a', 'b', 'c'])
    expect(asked()).toEqual([])
  })

  it('are asked 220 ms after the last key; the rows shown stay until the answer', async () => {
    await open()
    await type('sh', 219)
    const { answer } = late()
    await type(' shako ', 219)
    expect(asked()).toEqual([])
    await vi.advanceTimersByTimeAsync(1)
    expect(asked()).toEqual(['shako'])
    expect([shown(), foundItems.text, foundItems.awaited]).toEqual([['a', 'b', 'c'], '', false])
    answer(['b'])
    await flushPromises()
    expect([shown(), foundItems.text]).toEqual([['b'], 'shako'])
  })

  it('are all of them again as soon as the text is emptied, whatever comes later', async () => {
    await open('shako')
    expect(shown()).toEqual(['a', 'b'])
    const { answer } = late()
    await type('ring')
    text.value = ''
    await flushPromises()
    expect([shown(), foundItems.text]).toEqual([['a', 'b', 'c'], ''])
    answer(['c'])
    await flushPromises()
    expect(shown()).toEqual(['a', 'b', 'c'])
  })

  it('are never those of an older answer or failure', async () => {
    await open()
    const [older, failing] = [late(), late()]
    await type('s')
    await type('sh')
    await type('sha')
    older.answer(['c'])
    failing.fail(new Error('late'))
    await flushPromises()
    expect([shown(), foundItems.text, foundItems.error]).toEqual([['a', 'b'], 'sha', null])
  })

  it('are read again at once when the saves or the language of the items change, and not otherwise', async () => {
    await open('shako')
    store.status = { ...store.status! }
    await flushPromises()
    expect(asked()).toHaveLength(1)
    vi.mocked(api.itemIds).mockResolvedValue(['c'])
    store.revision++
    await flushPromises()
    expect(shown()).toEqual(['c'])
    store.status = { ...store.status!, itemLanguage: 'fr' }
    await flushPromises()
    expect(asked()).toEqual(['shako', 'shako', 'shako'])
  })

  it('stay with the reason of a failure, and are asked again at the next status', async () => {
    await open('shako')
    vi.mocked(api.itemIds).mockRejectedValueOnce(new Error('Unreadable'))
    await type('ring')
    expect([shown(), foundItems.text, foundItems.error]).toEqual([['a', 'b'], 'shako', 'Unreadable'])
    vi.mocked(api.itemIds).mockResolvedValue(['c'])
    store.status = { ...store.status! }
    await flushPromises()
    expect([shown(), foundItems.text, foundItems.error]).toEqual([['c'], 'ring', null])
  })

  it('lose the reason of a failure when the text is emptied', async () => {
    vi.mocked(api.itemIds).mockRejectedValueOnce(new Error('Unreadable'))
    await open('shako')
    expect(foundItems.error).toBe('Unreadable')
    text.value = ''
    await flushPromises()
    expect(foundItems.error).toBeNull()
  })

  // nothing shows yet: the whole list would only pass by
  it('are awaited when a view opens with a text not read yet, until the answer or the failure', async () => {
    const [first, second] = [late(), late()]
    const w = await open('shako')
    expect([foundItems.awaited, shown(), emptyText(['a'], 'spare.none')]).toEqual([true, [], 'Loading…'])
    first.answer(['a'])
    await flushPromises()
    expect([foundItems.awaited, shown()]).toEqual([false, ['a']])
    w.unmount()
    await open('ring')
    expect(foundItems).toMatchObject({ awaited: true, text: '', ids: null })
    second.fail(new Error('Unreadable'))
    await flushPromises()
    expect([foundItems.awaited, shown()]).toEqual([false, ['a', 'b', 'c']])
  })

  it('say that nothing matches, unless the list has nothing to filter', async () => {
    vi.mocked(api.itemIds).mockResolvedValue([])
    await open('zzz')
    expect(emptyText(['a'], 'spare.none')).toBe('No item matches the search.')
    expect(emptyText([], 'spare.none')).toBe('Nothing to give away: every copy is worth keeping.')
  })

  it('serve the next view with the same text without a request', async () => {
    const w = await open('shako')
    w.unmount()
    await open('shako')
    expect(asked()).toEqual(['shako'])
    expect([foundItems.awaited, shown()]).toEqual([false, ['a', 'b']])
  })

  it('are not read while the view is kept behind another one, but as soon as it is back', async () => {
    text.value = 'shako'
    const isShown = ref(true)
    mount(() => h(KeepAlive, () => (isShown.value ? h(View) : h('i'))))
    await flushPromises()
    isShown.value = false
    await flushPromises()
    store.revision++
    await flushPromises()
    expect(asked()).toHaveLength(1)
    isShown.value = true
    await flushPromises()
    expect(asked()).toHaveLength(2)
  })
})
