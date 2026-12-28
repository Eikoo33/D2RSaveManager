/** @module-tag unit */
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import type { Status } from './api'
import { offerUndo, withdrawUndo } from './moveUndo'
import { closeToast, store, toast } from './store'

const texts = () => store.toasts.map((message) => message.text)

beforeEach(() => {
  vi.useFakeTimers()
  store.status = { language: 'en' } as Status
  withdrawUndo()
  store.toasts.splice(0)
})
afterEach(() => vi.useRealTimers())

describe('undo of a move, offered in its message', () => {
  it.each([
    ['en', 'Undo'],
    ['fr', 'Annuler'],
  ])('stays ten seconds, with its button (%s)', (language, label) => {
    store.status = { language } as Status
    offerUndo('Shako moved', vi.fn())
    expect(store.toasts).toMatchObject([{ kind: 'ok', text: 'Shako moved', closable: false, action: { label } }])
    vi.advanceTimersByTime(9999)
    expect(texts()).toEqual(['Shako moved'])
    vi.advanceTimersByTime(1)
    expect(texts()).toEqual([])
  })

  it('runs once, even when its button is clicked again while the message fades away', () => {
    const undo = vi.fn()
    offerUndo('Shako moved', undo)
    const { id, action } = store.toasts[0]
    // as the application does: the message goes first
    closeToast(id)
    action!.run()
    action!.run()
    expect(undo).toHaveBeenCalledOnce()
  })

  it('ends with its message: after ten seconds, a click while the message fades away does nothing', () => {
    const undo = vi.fn()
    offerUndo('Shako moved', undo)
    const { action } = store.toasts[0]
    vi.advanceTimersByTime(10_000)
    action!.run()
    expect(undo).not.toHaveBeenCalled()
  })

  it('is not ended by the ten seconds of the former offer', () => {
    const undo = vi.fn()
    offerUndo('Shako moved', vi.fn())
    vi.advanceTimersByTime(6000)
    offerUndo('Ring moved', undo)
    vi.advanceTimersByTime(4000)
    expect(texts()).toEqual(['Ring moved'])
    store.toasts[0].action!.run()
    expect(undo).toHaveBeenCalledOnce()
  })

  it('is replaced by the offer of the next move: the old button does nothing', () => {
    const [first, second] = [vi.fn(), vi.fn()]
    offerUndo('Shako moved', first)
    const old = store.toasts[0].action!
    offerUndo('Ring moved', second)
    expect(texts()).toEqual(['Ring moved'])
    old.run()
    expect(first).not.toHaveBeenCalled()
    store.toasts[0].action!.run()
    expect(second).toHaveBeenCalledOnce()
  })

  it('goes away with the next message: its button does nothing', () => {
    const undo = vi.fn()
    toast('Scan done')
    offerUndo('Shako moved', undo)
    expect(texts()).toEqual(['Scan done', 'Shako moved'])
    const { action } = store.toasts[1]
    toast('Folder created')
    expect(texts()).toEqual(['Scan done', 'Folder created'])
    action!.run()
    expect(undo).not.toHaveBeenCalled()
  })

  it('goes away when it is withdrawn: its button does nothing', () => {
    const undo = vi.fn()
    offerUndo('Shako moved', undo)
    const { action } = store.toasts[0]
    withdrawUndo()
    expect(texts()).toEqual([])
    action!.run()
    expect(undo).not.toHaveBeenCalled()
  })
})
