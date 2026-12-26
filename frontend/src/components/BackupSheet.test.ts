import { enableAutoUnmount, flushPromises, mount } from '@vue/test-utils'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { defineComponent, h } from 'vue'
import {
  api,
  ApiError,
  type BackupCopy,
  type CharacterInfo,
  type GameMode,
  type RestoreResult,
  type Status,
} from '../api'
import { CHARACTER, EMPTY_SHEET, full, openTab } from '../characterSheet.fixture'
import { confirmDialog, dialog } from '../dialogs'
import { breakdown, characterStats } from '../statValues.fixture'
import { store } from '../store'
import BackupSheet from './BackupSheet.vue'
import DialogHost from './DialogHost.vue'

enableAutoUnmount(afterEach)

const COPY: BackupCopy = { day: '20261216-ROTW', date: '2026-12-16', characterCount: 3 }
const LYDIA = { id: '/Lydia', name: 'Lydia', folder: '', className: 'Sorceress' } as CharacterInfo

const EXPANSION: GameMode = { gameKind: 'expansion', hardcore: false }
/** status read: Expansion shown, interface in the language `language` */
const statusIn = (language: 'en' | 'fr') =>
  ({ language, muleRegex: '', gameMode: EXPANSION, gameModes: [EXPANSION] }) as Status

const text = (s: string) => s.replace(/\s+/g, ' ').trim()

/** the sheet, tested apart: only what this window puts in its header */
const CharacterDetail = defineComponent({
  name: 'CharacterDetail',
  props: ['character', 'backupDay', 'folders'],
  emits: ['close'],
  setup: (_, { slots }) => () => h('header', [h('p', { class: 'marks' }, slots.marks?.()), slots.actions?.()]),
})

beforeEach(() => {
  vi.restoreAllMocks()
  dialog.current = null
  store.status = statusIn('en')
})

/** the window opened on Lydia (active) in the backup of December 16 */
const sheetOpen = () =>
  mount(BackupSheet, {
    props: { character: LYDIA, copy: COPY },
    global: { stubs: { CharacterDetail } },
    attachTo: document.body,
  })
type W = ReturnType<typeof sheetOpen>

describe('sheet of a character of a backup', () => {
  it('opens the read-only sheet in a window over the page, at the size of the sheet, named by both', () => {
    const w = sheetOpen()
    const dialogBox = w.get<HTMLElement>('[role="dialog"]')
    expect(dialogBox.attributes('aria-label')).toBe('Lydia · Backup of Wednesday, December 16, 2026')
    const size = ['--pop-w', '--pop-h'].map((name) => dialogBox.element.style.getPropertyValue(name))
    expect(size).toEqual(['900px', '730px'])
    expect(w.getComponent(CharacterDetail).props()).toEqual({
      character: LYDIA,
      backupDay: '20261216-ROTW',
      folders: [],
    })
  })

  it.each([
    ['en', ['Backup of Wednesday, December 16, 2026', 'Read only'], 'Restore'],
    ['fr', ['Backup du mercredi 16 décembre 2026', 'Lecture seule'], 'Restaurer'],
  ] as const)('writes the day, the mark and the main button in the header (%s)', (language, marks, action) => {
    store.status = statusIn(language)
    const w = sheetOpen()
    expect(w.findAll('.marks .badge').map((b) => b.text())).toEqual(marks)
    expect(w.get('header button.primary').text()).toBe(action)
  })

  it('closes with the cross of the sheet or with Escape', async () => {
    const w = sheetOpen()
    w.getComponent(CharacterDetail).vm.$emit('close')
    expect(w.emitted('close')).toHaveLength(1)
    // the window itself has the focus when it opens
    await w.get('[role="dialog"]').trigger('keydown', { key: 'Escape' })
    expect(w.emitted('close')).toHaveLength(2)
  })

  it('closes when the game mode shown changes: the backup is no longer of the mode', async () => {
    const w = sheetOpen()
    store.status = { ...statusIn('en') }
    await flushPromises()
    expect(w.emitted('close')).toBeUndefined()
    store.status = { ...statusIn('en'), gameMode: { gameKind: 'rotw', hardcore: false } }
    await flushPromises()
    expect(w.emitted('close')).toHaveLength(1)
  })
})

describe('Escape in the window, with the real sheet', () => {
  const at = (id: string, x: number) => ({ ...full(id, 'inventory'), x, y: 0 })
  /** source of the strength: a hidden quiver, which no tile of the Character tab draws */
  const quiver = { kind: 'item' as const, name: 'Arrows', pieces: null, itemId: 'Arrows', value: 15 }

  async function open() {
    vi.spyOn(api, 'backupCharacter').mockResolvedValue({
      ...EMPTY_SHEET,
      items: [at('Shako', 0), at('Ring', 3)],
      hiddenItems: [at('Arrows', 6)],
      stats: { ...characterStats(), equippedSources: [breakdown({ strength: [quiver] }), breakdown()] },
    } as never)
    const w = mount(BackupSheet, {
      props: { character: CHARACTER, copy: COPY },
      global: { stubs: ['ItemTooltip'] },
      attachTo: document.body,
    })
    await flushPromises()
    return w
  }
  type W = Awaited<ReturnType<typeof open>>
  const box = (w: W) => w.get<HTMLElement>('[role="dialog"][aria-modal]').element
  const press = async (target: Element) => {
    target.dispatchEvent(new KeyboardEvent('keydown', { key: 'Escape', bubbles: true, cancelable: true }))
    await flushPromises()
  }
  const show = async (w: W, name: string) => {
    await w.get(`.tile[title="${name}"]`).trigger('click')
    await flushPromises()
  }
  /** cards shown, and requests to close the window */
  const state = (w: W) => [w.findAll('.card-column').length, w.emitted('close')?.length ?? 0]

  it('closes every card first, even pinned, wherever the focus is in the window, then the window', async () => {
    const w = await open()
    await show(w, 'Shako')
    await w.get('.card-column button.pin').trigger('click')
    await show(w, 'Ring')
    expect(state(w)).toEqual([2, 0])
    await press(box(w))
    expect(state(w)).toEqual([0, 0])
    await press(document.activeElement!)
    expect(state(w)).toEqual([0, 1])
  })

  it('empties a search field that holds a text first, and closes neither a card nor the window meanwhile', async () => {
    const w = await open()
    const field = w.get<HTMLInputElement>('input[type="search"]')
    /** the browser empties the field, unless the default action of the key is prevented */
    const pressInField = async () => {
      const key = new KeyboardEvent('keydown', { key: 'Escape', bubbles: true, cancelable: true })
      field.element.dispatchEvent(key)
      if (!key.defaultPrevented) await field.setValue('')
      await flushPromises()
    }
    await field.setValue('shako')
    await pressInField()
    expect([field.element.value, ...state(w)]).toEqual(['', 0, 0])

    await show(w, 'Shako')
    await field.setValue('shako')
    await pressInField()
    expect([field.element.value, ...state(w)]).toEqual(['', 1, 0])
    await pressInField()
    expect(state(w)).toEqual([0, 0])
    await pressInField()
    expect(state(w)).toEqual([0, 1])
  })

  it('closes a question open over the window first', async () => {
    const w = await open()
    await show(w, 'Shako')
    void confirmDialog('Sure?', '')
    const dialogs = mount(DialogHost, { attachTo: document.body })
    await flushPromises()
    await press(dialogs.get('.dialog').element)
    expect([dialog.current, ...state(w)]).toEqual([null, 1, 0])
    await press(document.activeElement!)
    expect(state(w)).toEqual([0, 0])
  })

  it('keeps the focus in the window after the card of an item without a tile: the next press is heard', async () => {
    const w = await open()
    await openTab(w, 'Character')
    w.get<HTMLElement>('.stats-main button.value').element.focus()
    await flushPromises()
    await w.get('.stats-main .sources .link').trigger('click')
    w.get<HTMLElement>('.card-column').element.focus()
    await flushPromises()
    await press(document.activeElement!)
    expect(state(w)).toEqual([0, 0])
    expect(document.activeElement).toBe(box(w))
    await press(document.activeElement!)
    expect(state(w)).toEqual([0, 1])
  })
})

describe('restore', () => {
  /** set-aside folder, in the data folder of the application: a full Windows path */
  const SET_ASIDE = 'C:\\Users\\player\\.d2r-save-manager\\set-aside\\20261216\\Lydia-143012'
  const RESULT: RestoreResult = {
    name: 'Lydia',
    folder: '',
    replaced: true,
    setAside: SET_ASIDE,
    files: ['Lydia.d2s'],
  }

  const restoreButton = (w: W) => w.get('header button.restore')

  /** Restore pressed, then the confirmation accepted */
  async function restoreConfirmed(w: W) {
    await restoreButton(w).trigger('click')
    dialog.current!.resolve('ok')
    await flushPromises()
  }

  it('asks for a confirmation that explains the replacement and the set-aside', async () => {
    const restore = vi.spyOn(api, 'restoreCharacter')
    const w = sheetOpen()
    await restoreButton(w).trigger('click')
    expect(dialog.current).toMatchObject({
      kind: 'confirm',
      title: 'Restore Lydia?',
      message:
        'The version of Lydia from the backup of Wednesday, December 16, 2026 replaces the current character of ' +
        'that name in the saves. The current character is not deleted: its files are moved into the set-aside ' +
        'folder of the application data folder, from where you can put it back by hand.',
      okLabel: 'Restore',
    })
    expect(restore).not.toHaveBeenCalled()
  })

  it('confirmation refused: nothing is restored', async () => {
    const restore = vi.spyOn(api, 'restoreCharacter')
    const w = sheetOpen()
    await restoreButton(w).trigger('click')
    dialog.current!.resolve(null)
    await flushPromises()
    expect(restore).not.toHaveBeenCalled()
    expect(w.find('.restored').exists()).toBe(false)
    expect(restoreButton(w).attributes('disabled')).toBeUndefined()
  })

  it('confirmed: restores the character, names its place and the set-aside, refreshes the views', async () => {
    const restore = vi.spyOn(api, 'restoreCharacter').mockResolvedValue(RESULT)
    const status = vi.spyOn(api, 'status').mockResolvedValue(statusIn('en'))
    const revision = store.revision
    const w = sheetOpen()
    await restoreConfirmed(w)
    expect(restore).toHaveBeenCalledWith('20261216-ROTW', '', 'Lydia')
    expect(w.findAll('.restored p').map((p) => text(p.text()))).toEqual([
      'Lydia restored to Active characters.',
      `The character it replaced was set aside in ${SET_ASIDE}.`,
    ])
    expect(w.find('.error-text').exists()).toBe(false)
    expect(store.revision).toBe(revision + 1)
    expect(status).toHaveBeenCalled()
  })

  it('the path of the set-aside is a code of its own, that can be copied as is', async () => {
    vi.spyOn(api, 'restoreCharacter').mockResolvedValue(RESULT)
    vi.spyOn(api, 'status').mockResolvedValue(statusIn('en'))
    const w = sheetOpen()
    await restoreConfirmed(w)
    expect(w.findAll('.restored code.path').map((c) => c.text())).toEqual([SET_ASIDE])
  })

  it('in French: the confirmation and the set-aside, with the full path', async () => {
    store.status = { ...store.status!, language: 'fr' }
    vi.spyOn(api, 'restoreCharacter').mockResolvedValue(RESULT)
    vi.spyOn(api, 'status').mockResolvedValue(statusIn('fr'))
    const w = sheetOpen()
    await restoreButton(w).trigger('click')
    expect(dialog.current?.message).toBe(
      'La version de Lydia du backup du mercredi 16 décembre 2026 remplace le personnage du même nom dans les ' +
        "sauvegardes. Le personnage actuel n'est pas supprimé : ses fichiers sont déplacés dans le dossier set-aside " +
        "du dossier de données de l'application, d'où vous pouvez le remettre en place à la main.",
    )
    dialog.current!.resolve('ok')
    await flushPromises()
    expect(w.findAll('.restored p').map((p) => text(p.text()))[1]).toBe(
      `Le personnage remplacé a été mis de côté dans ${SET_ASIDE}.`,
    )
  })

  it('without a replaced character, says so; the archive folder is named', async () => {
    vi.spyOn(api, 'restoreCharacter').mockResolvedValue({ ...RESULT, folder: 'Mules', replaced: false, setAside: null })
    vi.spyOn(api, 'status').mockResolvedValue(statusIn('en'))
    const w = sheetOpen()
    await restoreConfirmed(w)
    expect(w.findAll('.restored p').map((p) => text(p.text()))).toEqual([
      'Lydia restored to “Mules”.',
      'No current character was replaced.',
    ])
  })

  it.each([
    ['GAME_RUNNING', 409, 'Diablo II: Resurrected is running: quit the game before restoring.'],
    ['FILE_EXISTS', 409, 'Several characters are named Lydia (Active characters, “Mules”): keep only one.'],
    ['BAD_REQUEST', 400, 'Invalid folder name: “../Mules”'],
    ['IO_ERROR', 500, 'Restore interrupted (disk full), files put back'],
    ['DIFFERENT_GAME_MODE', 409, 'Lydia of the backup is not a character of the game mode shown.'],
  ])('refused (%s): the message of the API, without a refresh', async (code, httpStatus, message) => {
    vi.spyOn(api, 'restoreCharacter').mockRejectedValue(new ApiError(httpStatus, code, message))
    const revision = store.revision
    const w = sheetOpen()
    await restoreConfirmed(w)
    expect(w.find('header .outcome.error-text').text()).toBe(message)
    expect(w.find('.restored').exists()).toBe(false)
    expect(store.revision).toBe(revision)
    expect(restoreButton(w).attributes('disabled')).toBeUndefined()
  })

  it('the button is disabled during the restore', async () => {
    let finish!: (r: RestoreResult) => void
    vi.spyOn(api, 'restoreCharacter').mockReturnValue(new Promise((resolve) => (finish = resolve)))
    vi.spyOn(api, 'status').mockResolvedValue(statusIn('en'))
    const w = sheetOpen()
    await restoreConfirmed(w)
    expect(restoreButton(w).attributes('disabled')).toBeDefined()
    finish(RESULT)
    await flushPromises()
    expect(restoreButton(w).attributes('disabled')).toBeUndefined()
  })

  it('a refusal then a success on the same sheet: only the success stays shown', async () => {
    vi.spyOn(api, 'restoreCharacter')
      .mockRejectedValueOnce(new ApiError(409, 'GAME_RUNNING', 'Game running'))
      .mockResolvedValueOnce(RESULT)
    vi.spyOn(api, 'status').mockResolvedValue(statusIn('en'))
    const w = sheetOpen()
    await restoreConfirmed(w)
    expect(w.find('header .outcome.error-text').text()).toBe('Game running')
    await restoreConfirmed(w)
    expect(w.find('.restored').exists()).toBe(true)
    expect(w.find('.error-text').exists()).toBe(false)
  })

  it('a success then a refusal on the same sheet: only the refusal stays shown', async () => {
    vi.spyOn(api, 'restoreCharacter')
      .mockResolvedValueOnce(RESULT)
      .mockRejectedValueOnce(new ApiError(409, 'GAME_RUNNING', 'Game running'))
    vi.spyOn(api, 'status').mockResolvedValue(statusIn('en'))
    const w = sheetOpen()
    await restoreConfirmed(w)
    expect(w.find('.restored').exists()).toBe(true)
    await restoreConfirmed(w)
    expect(w.find('header .outcome.error-text').text()).toBe('Game running')
    expect(w.find('.restored').exists()).toBe(false)
  })

  it('a new confirmation refused keeps the result of the previous restore', async () => {
    const restore = vi.spyOn(api, 'restoreCharacter').mockResolvedValue(RESULT)
    vi.spyOn(api, 'status').mockResolvedValue(statusIn('en'))
    const w = sheetOpen()
    await restoreConfirmed(w)
    await restoreButton(w).trigger('click')
    dialog.current!.resolve(null)
    await flushPromises()
    expect(restore).toHaveBeenCalledTimes(1)
    expect(w.findAll('.restored p').map((p) => text(p.text()))).toEqual([
      'Lydia restored to Active characters.',
      `The character it replaced was set aside in ${SET_ASIDE}.`,
    ])
  })

  it('keeps the focus in the window during the restore, whose button is disabled: Escape still closes it', async () => {
    vi.spyOn(api, 'restoreCharacter').mockReturnValue(new Promise(() => {}))
    const w = sheetOpen()
    const button = restoreButton(w).element as HTMLElement
    button.focus()
    await restoreConfirmed(w)
    expect(document.activeElement).toBe(w.get('[role="dialog"]').element)
  })
})
