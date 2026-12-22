import { enableAutoUnmount, flushPromises, mount } from '@vue/test-utils'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { defineComponent, h, KeepAlive, ref } from 'vue'
import {
  api,
  ApiError,
  type BackupCopy,
  type BackupOverview,
  type BackupRun,
  type CharacterInfo,
  type GameMode,
  type RestoreResult,
  type Status,
} from '../api'
import { backups, keepOverview, newBackups } from '../backups'
import { dialog } from '../dialogs'
import { store } from '../store'
import BackupRestore from './BackupRestore.vue'

enableAutoUnmount(afterEach)

const COPIES: BackupCopy[] = [
  { day: '20261216-ROTW', date: '2026-12-16', characterCount: 3 },
  { day: '20261201-ROTW', date: '2026-12-01', characterCount: 1 },
]

function character(over: Partial<CharacterInfo> = {}): CharacterInfo {
  return {
    id: '/Azula',
    name: 'Azula',
    folder: '',
    archived: false,
    classId: 0,
    className: 'Amazon',
    level: 90,
    hardcore: false,
    dead: false,
    ladder: false,
    gameVersion: 2,
    gameVersionLabel: 'LoD',
    gameKind: 'expansion',
    saveVersion: 99,
    lastModified: 0,
    gold: 0,
    stashGold: 0,
    itemCount: 3,
    files: [],
    error: null,
    hasMercenary: false,
    hasCube: false,
    homonymFolders: [],
    ...over,
  }
}

const AZULA = character()
const LYDIA = character({ id: '/Lydia', name: 'Lydia', classId: 1, className: 'Sorceress' })
const MULE = character({ id: 'Mules/Rune', name: 'Rune', folder: 'Mules', archived: true })
const OLD = character({ id: 'Anciens/Vieux', name: 'Vieux', folder: 'Anciens', archived: true })

/** state of the backups: a folder set and present on the disk */
const BACKUP = { dir: 'D:\\Backups', dirExists: true } as BackupOverview

/** game mode shown at first, which has saves */
const EXPANSION: GameMode = { gameKind: 'expansion', hardcore: false }
/** status read: Expansion shown, which has saves, interface in the language `language` */
const statusIn = (language: 'en' | 'fr') =>
  ({ language, muleRegex: '', gameMode: EXPANSION, gameModes: [EXPANSION] }) as Status

const text = (s: string) => s.replace(/\s+/g, ' ').trim()

beforeEach(() => {
  vi.restoreAllMocks()
  dialog.current = null
  Object.assign(backups, newBackups())
  // the game mode shown has saves (the case of an empty mode is tested apart)
  store.status = statusIn('en')
  vi.spyOn(api, 'backup').mockResolvedValue(BACKUP)
})

/** the sub-tab, with the sheet (tested apart) replaced by a stub */
async function view() {
  const w = mount(BackupRestore, { global: { stubs: { CharacterDetail: true } } })
  await flushPromises()
  return w
}

describe('list of the backups', () => {
  it('lists the dated backups, the most recent first, with their date and their number of characters', async () => {
    vi.spyOn(api, 'backupCopies').mockResolvedValue(COPIES)
    const w = await view()
    expect(w.findAll('.copy').map((c) => [c.find('.date').text(), c.find('.count').text()])).toEqual([
      ['Wednesday, December 16, 2026', '3 characters'],
      ['Tuesday, December 1, 2026', '1 character'],
    ])
  })

  it('dates the backups in the language of the interface', async () => {
    store.status = { ...store.status!, language: 'fr' }
    vi.spyOn(api, 'backupCopies').mockResolvedValue(COPIES)
    const w = await view()
    expect(w.findAll('.copy').map((c) => [c.find('.date').text(), c.find('.count').text()])).toEqual([
      ['mercredi 16 décembre 2026', '3 personnages'],
      ['mardi 1 décembre 2026', '1 personnage'],
    ])
  })

  it('writes 0 characters in the singular in French, in the plural in English', async () => {
    vi.spyOn(api, 'backupCopies').mockResolvedValue([{ day: '20261216-ROTW', date: '2026-12-16', characterCount: 0 }])
    expect((await view()).find('.copy .count').text()).toBe('0 characters')
    store.status = { ...store.status!, language: 'fr' }
    expect((await view()).find('.copy .count').text()).toBe('0 personnage')
  })

  it('without a backup folder: the message of the API and a pointer to the Settings sub-tab', async () => {
    const message = 'No backup folder is set.'
    vi.spyOn(api, 'backupCopies').mockRejectedValue(new ApiError(400, 'BAD_REQUEST', message))
    const w = await view()
    expect(w.find('.error-text').text()).toBe(message)
    expect(w.find('.hint').text()).toBe('Choose the backup folder in the Settings sub-tab.')
    expect(w.findAll('.copy')).toHaveLength(0)
  })

  it('another error: its message alone', async () => {
    vi.spyOn(api, 'backupCopies').mockRejectedValue(new Error('Server unreachable'))
    const w = await view()
    expect(w.find('.error-text').text()).toBe('Server unreachable')
    expect(w.find('.hint').exists()).toBe(false)
  })

  it('no backup yet: a message', async () => {
    vi.spyOn(api, 'backupCopies').mockResolvedValue([])
    const w = await view()
    expect(w.find('.empty').text()).toBe('No backup yet: the dated backups appear here after the first backup.')
    expect(w.find('.error-text').exists()).toBe(false)
  })

  it('no backup in a game mode shown without any save: says so and names the mode', async () => {
    store.status = { ...store.status!, gameMode: { gameKind: 'rotw', hardcore: true }, gameModes: [EXPANSION] }
    vi.spyOn(api, 'backupCopies').mockResolvedValue([])
    const w = await view()
    expect(w.find('.empty').text()).toBe('No save in Reign of the Warlock, Hardcore.')
  })

  it('reads the backups again each time the sub-tab comes back (backup folder set meanwhile)', async () => {
    const read = vi
      .spyOn(api, 'backupCopies')
      .mockRejectedValueOnce(new ApiError(400, 'BAD_REQUEST', 'No backup folder is set.'))
      .mockResolvedValueOnce(COPIES)
    const shown = ref(true)
    const Host = defineComponent(() => () => h(KeepAlive, null, [shown.value ? h(BackupRestore) : h('p')]))
    const w = mount(Host)
    await flushPromises()
    expect(w.find('.error-text').exists()).toBe(true)
    shown.value = false
    await flushPromises()
    shown.value = true
    await flushPromises()
    expect(read).toHaveBeenCalledTimes(2)
    expect(w.findAll('.copy')).toHaveLength(2)
    expect(w.find('.error-text').exists()).toBe(false)
  })

  it('while reading: “Loading…”', async () => {
    vi.spyOn(api, 'backupCopies').mockReturnValue(new Promise(() => {}))
    const w = mount(BackupRestore)
    await flushPromises()
    expect(w.find('.empty').text()).toBe('Loading…')
  })
})

describe('backup finished while the list is shown', () => {
  /** state of the backups after the run `id` */
  const after = (id: number) => ({ ...BACKUP, lastRun: { id } as BackupRun })
  /** backup of the next day, the one the run makes */
  const NEW_COPY: BackupCopy = { day: '20261217-ROTW', date: '2026-12-17', characterCount: 3 }
  const days = (w: Awaited<ReturnType<typeof view>>) => w.findAll('.copy .date').map((d) => d.text())

  beforeEach(() => {
    vi.useFakeTimers({ toFake: ['setInterval', 'clearInterval'] })
  })
  afterEach(() => {
    vi.useRealTimers()
  })

  it('reads the backups again when an automatic run ends, seen within 5 seconds, and only then', async () => {
    vi.mocked(api.backup).mockResolvedValue(after(1))
    const read = vi.spyOn(api, 'backupCopies').mockResolvedValue(COPIES)
    const w = await view()
    vi.advanceTimersByTime(5000)
    await flushPromises()
    expect(api.backup).toHaveBeenCalledTimes(2)
    expect(read).toHaveBeenCalledTimes(1)
    vi.mocked(api.backup).mockResolvedValue(after(2))
    read.mockResolvedValue([NEW_COPY, ...COPIES])
    vi.advanceTimersByTime(5000)
    await flushPromises()
    expect(read).toHaveBeenCalledTimes(2)
    expect(days(w)).toEqual([
      'Thursday, December 17, 2026',
      'Wednesday, December 16, 2026',
      'Tuesday, December 1, 2026',
    ])
  })

  it('stays silent when the state can no longer be read', async () => {
    const read = vi.spyOn(api, 'backupCopies').mockResolvedValue(COPIES)
    const w = await view()
    vi.mocked(api.backup).mockRejectedValue(new Error('Server unreachable'))
    vi.advanceTimersByTime(5000)
    await flushPromises()
    expect(api.backup).toHaveBeenCalledTimes(2)
    expect(read).toHaveBeenCalledTimes(1)
    expect(w.find('.error-text').exists()).toBe(false)
    expect(days(w)).toHaveLength(2)
  })

  it('a run that ends while the sub-tab is hidden: the backups are read once, when it comes back', async () => {
    vi.mocked(api.backup).mockResolvedValue(after(1))
    const read = vi.spyOn(api, 'backupCopies').mockResolvedValue(COPIES)
    const shown = ref(true)
    mount(defineComponent(() => () => h(KeepAlive, null, [shown.value ? h(BackupRestore) : h('p')])))
    await flushPromises()
    shown.value = false
    await flushPromises()
    // the Settings sub-tab sees the end of the run
    vi.mocked(api.backup).mockResolvedValue(after(2))
    keepOverview(after(2))
    vi.advanceTimersByTime(20000)
    await flushPromises()
    expect(read).toHaveBeenCalledTimes(1)
    shown.value = true
    await flushPromises()
    expect(read).toHaveBeenCalledTimes(2)
  })
})

/** the view open on the characters of the backup of December 16 */
async function backupOpen(characters: CharacterInfo[] = [AZULA, MULE, LYDIA, OLD]) {
  vi.spyOn(api, 'backupCopies').mockResolvedValue(COPIES)
  const read = vi.spyOn(api, 'backupCharacters').mockResolvedValue(characters)
  const w = await view()
  await w.findAll('.copy')[0].trigger('click')
  await flushPromises()
  return { w, read }
}

const sections = (w: Awaited<ReturnType<typeof view>>) =>
  w
    .findAll('.section')
    .map((s) => [text(s.find('.section-title').text()), s.findAll('.card .name').map((n) => n.text())])

describe('characters of a backup', () => {
  it('a click on a backup shows its characters as cards, the active ones then each archive folder', async () => {
    const { w, read } = await backupOpen()
    expect(read).toHaveBeenCalledWith('20261216-ROTW')
    expect(w.find('h2').text()).toBe('Backup of Wednesday, December 16, 2026')
    expect(w.findAll('.copy')).toHaveLength(0)
    expect(sections(w)).toEqual([
      ['Active characters (2)', ['Azula', 'Lydia']],
      ['Anciens (1)', ['Vieux']],
      ['Mules (1)', ['Rune']],
    ])
    // read-only cards: no box to check, no drag
    expect(w.find('.card input[type="checkbox"]').exists()).toBe(false)
    expect(w.find('.card').attributes('draggable')).toBe('false')
  })

  it('without an active character, only the archive folders', async () => {
    const { w } = await backupOpen([MULE])
    expect(sections(w)).toEqual([['Mules (1)', ['Rune']]])
  })

  it('a backup without characters: a message', async () => {
    const { w } = await backupOpen([])
    expect(w.find('.empty').text()).toBe('No character in this backup.')
  })

  it('while reading: “Loading…”', async () => {
    vi.spyOn(api, 'backupCopies').mockResolvedValue(COPIES)
    vi.spyOn(api, 'backupCharacters').mockReturnValue(new Promise(() => {}))
    const w = await view()
    await w.findAll('.copy')[1].trigger('click')
    expect(w.find('h2').text()).toBe('Backup of Tuesday, December 1, 2026')
    expect(w.find('.empty').text()).toBe('Loading…')
  })

  it('a refused read: the message of the API', async () => {
    vi.spyOn(api, 'backupCopies').mockResolvedValue(COPIES)
    vi.spyOn(api, 'backupCharacters').mockRejectedValue(new ApiError(404, 'NOT_FOUND', 'Backup not found: 20261216'))
    const w = await view()
    await w.findAll('.copy')[0].trigger('click')
    await flushPromises()
    expect(w.find('.error-text').text()).toBe('Backup not found: 20261216')
    expect(w.findAll('.section')).toHaveLength(0)
  })

  it('“All backups” goes back to the list of the backups', async () => {
    const { w } = await backupOpen()
    const back = w.find('button.back')
    expect(back.text()).toBe('← All backups')
    expect(back.classes()).not.toContain('ghost')
    await back.trigger('click')
    expect(w.findAll('.copy')).toHaveLength(2)
    expect(w.find('.section').exists()).toBe(false)
  })
})

describe('late answers of a backup that was left', () => {
  /** a reading of the characters whose answer (or refusal) is given by hand */
  function pending() {
    let resolve!: (c: CharacterInfo[]) => void
    let reject!: (e: Error) => void
    const promise = new Promise<CharacterInfo[]>((res, rej) => {
      resolve = res
      reject = rej
    })
    return { promise, resolve, reject }
  }

  /** opens the backup `first`, goes back to the list and opens the backup `second`: two readings pending */
  async function reopened(first: number, second: number) {
    const a = pending()
    const b = pending()
    vi.spyOn(api, 'backupCopies').mockResolvedValue(COPIES)
    const read = vi.spyOn(api, 'backupCharacters').mockReturnValueOnce(a.promise).mockReturnValueOnce(b.promise)
    const w = await view()
    await w.findAll('.copy')[first].trigger('click')
    await w.find('button.back').trigger('click')
    await w.findAll('.copy')[second].trigger('click')
    return { w, read, a, b }
  }

  it('the first answer, received after the second one, does not replace the characters shown', async () => {
    vi.spyOn(api, 'restoreCharacter').mockResolvedValue({
      name: 'Rune',
      folder: 'Mules',
      replaced: false,
      setAside: null,
      files: [],
    })
    vi.spyOn(api, 'status').mockResolvedValue(statusIn('en'))
    const { w, a, b } = await reopened(0, 1)
    b.resolve([MULE])
    await flushPromises()
    a.resolve([AZULA, LYDIA])
    await flushPromises()
    expect(w.find('h2').text()).toBe('Backup of Tuesday, December 1, 2026')
    expect(sections(w)).toEqual([['Mules (1)', ['Rune']]])
    // the restore takes the version shown: the one of the backup of December 1
    const restore = vi.mocked(api.restoreCharacter)
    await w.findAll('.card')[0].trigger('click')
    await w.find('.backup-banner button.restore').trigger('click')
    dialog.current!.resolve('ok')
    await flushPromises()
    expect(restore).toHaveBeenCalledWith('20261201-ROTW', 'Mules', 'Rune')
  })

  it('the late refusal of the first reading shows no error on the backup shown', async () => {
    const { w, a, b } = await reopened(0, 1)
    b.resolve([MULE])
    await flushPromises()
    a.reject(new ApiError(404, 'NOT_FOUND', 'Backup not found: 20261216'))
    await flushPromises()
    expect(w.find('.error-text').exists()).toBe(false)
    expect(sections(w)).toEqual([['Mules (1)', ['Rune']]])
  })

  it('the same backup opened again: “Loading…” stays until the second reading answers', async () => {
    const { w, read, a, b } = await reopened(0, 0)
    expect(read).toHaveBeenNthCalledWith(2, '20261216-ROTW')
    a.resolve([AZULA, LYDIA])
    await flushPromises()
    expect(w.findAll('.empty').map((e) => e.text())).toEqual(['Loading…'])
    expect(w.find('.section').exists()).toBe(false)
    b.resolve([MULE])
    await flushPromises()
    expect(sections(w)).toEqual([['Mules (1)', ['Rune']]])
  })
})

describe('sheet of a character of the backup', () => {
  async function sheetOpen() {
    const opened = await backupOpen()
    await opened.w.findAll('.card')[1].trigger('click')
    return opened
  }

  it('a click on a card opens its read-only sheet, under the banner of the backup', async () => {
    const { w } = await sheetOpen()
    const detail = w.findComponent({ name: 'CharacterDetail' })
    expect(detail.props()).toMatchObject({ character: LYDIA, backupDay: '20261216-ROTW', folders: [] })
    expect(text(w.find('.backup-banner .label').text())).toBe('Backup of Wednesday, December 16, 2026')
    expect(w.find('.section').exists()).toBe(false)
  })

  it('“Characters of the backup” goes back to the cards of the backup, without reading them again', async () => {
    const { w, read } = await sheetOpen()
    const back = w.find('button.back')
    expect(back.text()).toBe('← Characters of the backup')
    expect(back.classes()).not.toContain('ghost')
    await back.trigger('click')
    expect(w.findComponent({ name: 'CharacterDetail' }).exists()).toBe(false)
    expect(w.findAll('.section')).toHaveLength(3)
    expect(read).toHaveBeenCalledTimes(1)
  })

  it('closing the sheet (✕) also goes back to the cards', async () => {
    const { w } = await sheetOpen()
    w.findComponent({ name: 'CharacterDetail' }).vm.$emit('close')
    await flushPromises()
    expect(w.findComponent({ name: 'CharacterDetail' }).exists()).toBe(false)
    expect(w.findAll('.section')).toHaveLength(3)
  })
})

describe('change of the game mode shown', () => {
  const ROTW = { gameKind: 'rotw', hardcore: false } as const
  /** backup of the same day, in the folder of Reign of the Warlock */
  const ROTW_COPY: BackupCopy = { day: '20261216-ROTW', date: '2026-12-16', characterCount: 1 }

  /** the game mode shown becomes Reign of the Warlock (switch of the header); the backend only serves `ROTW_COPY` */
  async function switchToRotw() {
    vi.mocked(api.backupCopies).mockResolvedValue([ROTW_COPY])
    store.status = { ...store.status!, gameMode: ROTW }
    await flushPromises()
  }

  it('reads the list of the backups again, those of the new mode', async () => {
    const copies = vi.spyOn(api, 'backupCopies').mockResolvedValue(COPIES)
    const w = await view()
    await switchToRotw()
    expect(copies).toHaveBeenCalledTimes(2)
    expect(w.findAll('.copy .date').map((d) => d.text())).toEqual(['Wednesday, December 16, 2026'])
  })

  it('closes the open backup, which is no longer of the mode, without reading its characters again', async () => {
    const { w, read } = await backupOpen()
    await switchToRotw()
    expect(read).toHaveBeenCalledTimes(1)
    expect(w.find('.section').exists()).toBe(false)
    expect(w.findAll('.copy')).toHaveLength(1)
  })

  it('also closes the open sheet of a character of the backup', async () => {
    const { w } = await backupOpen()
    await w.findAll('.card')[1].trigger('click')
    await switchToRotw()
    expect(w.findComponent({ name: 'CharacterDetail' }).exists()).toBe(false)
    expect(w.find('.backup-banner').exists()).toBe(false)
    expect(w.findAll('.copy')).toHaveLength(1)
  })

  it('a late answer of the backup that was left does not open its characters again', async () => {
    vi.spyOn(api, 'backupCopies').mockResolvedValue(COPIES)
    let answer!: (c: CharacterInfo[]) => void
    vi.spyOn(api, 'backupCharacters').mockReturnValue(new Promise((r) => (answer = r)))
    const w = await view()
    await w.findAll('.copy')[0].trigger('click')
    await switchToRotw()
    answer([AZULA])
    await flushPromises()
    expect(w.find('.section').exists()).toBe(false)
    expect(w.findAll('.copy')).toHaveLength(1)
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

  /** sheet of Lydia (active) opened from the backup of December 16 */
  async function sheetOpen() {
    const opened = await backupOpen()
    await opened.w.findAll('.card')[1].trigger('click')
    return opened.w
  }

  const restoreButton = (w: Awaited<ReturnType<typeof view>>) => w.find('.backup-banner button.restore')

  /** Restore pressed, then the confirmation accepted */
  async function restoreConfirmed(w: Awaited<ReturnType<typeof view>>) {
    await restoreButton(w).trigger('click')
    dialog.current!.resolve('ok')
    await flushPromises()
  }

  it('a framed Restore button, in the banner of the backup', async () => {
    const w = await sheetOpen()
    expect(restoreButton(w).text()).toBe('Restore')
    expect(restoreButton(w).classes()).toContain('primary')
    expect(restoreButton(w).classes()).not.toContain('ghost')
  })

  it('asks for a confirmation that explains the replacement and the set-aside', async () => {
    const restore = vi.spyOn(api, 'restoreCharacter')
    const w = await sheetOpen()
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
    const w = await sheetOpen()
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
    const w = await sheetOpen()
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
    const w = await sheetOpen()
    await restoreConfirmed(w)
    expect(w.findAll('.restored code.path').map((c) => c.text())).toEqual([SET_ASIDE])
  })

  it('in French: the confirmation and the set-aside, with the full path', async () => {
    store.status = { ...store.status!, language: 'fr' }
    vi.spyOn(api, 'restoreCharacter').mockResolvedValue(RESULT)
    vi.spyOn(api, 'status').mockResolvedValue(statusIn('fr'))
    const w = await sheetOpen()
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
    const w = await sheetOpen()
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
    const w = await sheetOpen()
    await restoreConfirmed(w)
    expect(w.find('.backup-banner ~ .error-text').text()).toBe(message)
    expect(w.find('.restored').exists()).toBe(false)
    expect(store.revision).toBe(revision)
    expect(restoreButton(w).attributes('disabled')).toBeUndefined()
  })

  it('the button is disabled during the restore', async () => {
    let finish!: (r: RestoreResult) => void
    vi.spyOn(api, 'restoreCharacter').mockReturnValue(new Promise((resolve) => (finish = resolve)))
    vi.spyOn(api, 'status').mockResolvedValue(statusIn('en'))
    const w = await sheetOpen()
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
    const w = await sheetOpen()
    await restoreConfirmed(w)
    expect(w.find('.backup-banner ~ .error-text').text()).toBe('Game running')
    await restoreConfirmed(w)
    expect(w.find('.restored').exists()).toBe(true)
    expect(w.find('.error-text').exists()).toBe(false)
  })

  it('a success then a refusal on the same sheet: only the refusal stays shown', async () => {
    vi.spyOn(api, 'restoreCharacter')
      .mockResolvedValueOnce(RESULT)
      .mockRejectedValueOnce(new ApiError(409, 'GAME_RUNNING', 'Game running'))
    vi.spyOn(api, 'status').mockResolvedValue(statusIn('en'))
    const w = await sheetOpen()
    await restoreConfirmed(w)
    expect(w.find('.restored').exists()).toBe(true)
    await restoreConfirmed(w)
    expect(w.find('.backup-banner ~ .error-text').text()).toBe('Game running')
    expect(w.find('.restored').exists()).toBe(false)
  })

  it('a new confirmation refused keeps the result of the previous restore', async () => {
    const restore = vi.spyOn(api, 'restoreCharacter').mockResolvedValue(RESULT)
    vi.spyOn(api, 'status').mockResolvedValue(statusIn('en'))
    const w = await sheetOpen()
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

  it('the message of a restore is cleared when another character is opened', async () => {
    vi.spyOn(api, 'restoreCharacter').mockRejectedValue(new ApiError(409, 'GAME_RUNNING', 'Game running'))
    const w = await sheetOpen()
    await restoreConfirmed(w)
    await w.find('button.back').trigger('click')
    await w.findAll('.card')[0].trigger('click')
    expect(w.find('.error-text').exists()).toBe(false)
  })
})

describe('opening of the backup folder', () => {
  it('the header opens the backup folder in the Explorer', async () => {
    vi.spyOn(api, 'backupCopies').mockResolvedValue(COPIES)
    const open = vi.spyOn(api, 'openBackupFolder').mockResolvedValue(undefined)
    const w = await view()
    const button = w.find('.restore-head button.open-folder')
    expect(button.text()).toBe('Open the backup folder')
    expect(button.classes()).not.toContain('ghost')
    expect(button.attributes('disabled')).toBeUndefined()
    await button.trigger('click')
    await flushPromises()
    expect(open).toHaveBeenCalledOnce()
    expect(w.find('.error-text').exists()).toBe(false)
  })

  it('a refused opening: the message of the backend, cleared by the next successful try', async () => {
    vi.spyOn(api, 'backupCopies').mockResolvedValue(COPIES)
    const open = vi
      .spyOn(api, 'openBackupFolder')
      .mockRejectedValueOnce(new ApiError(500, 'OPEN_FAILED', 'The Explorer could not be started.'))
      .mockResolvedValueOnce(undefined)
    const w = await view()
    await w.find('button.open-folder').trigger('click')
    await flushPromises()
    expect(w.find('.action-error').text()).toBe('The Explorer could not be started.')
    expect(w.find('.action-error').classes()).toContain('error-text')
    expect(w.findAll('.copy')).toHaveLength(2)
    await w.find('button.open-folder').trigger('click')
    await flushPromises()
    expect(open).toHaveBeenCalledTimes(2)
    expect(w.find('.action-error').exists()).toBe(false)
  })

  it('no folder set: the button of the header is disabled and its tooltip says why', async () => {
    vi.spyOn(api, 'backup').mockResolvedValue({ dir: '', dirExists: false } as BackupOverview)
    vi.spyOn(api, 'backupCopies').mockRejectedValue(new ApiError(400, 'BAD_REQUEST', 'No backup folder is set.'))
    const w = await view()
    const button = w.find('button.open-folder')
    expect(button.attributes('disabled')).toBeDefined()
    expect(button.attributes('title')).toBe('No backup folder is set: choose one in the Settings sub-tab.')
  })

  it('folder set but missing on the disk: the button is disabled and its tooltip names it', async () => {
    vi.spyOn(api, 'backup').mockResolvedValue({ dir: 'D:\\Backups', dirExists: false } as BackupOverview)
    vi.spyOn(api, 'backupCopies').mockResolvedValue([])
    const w = await view()
    const button = w.find('button.open-folder')
    expect(button.attributes('disabled')).toBeDefined()
    expect(button.attributes('title')).toBe('The backup folder D:\\Backups was not found on the disk.')
  })

  it('unreadable state of the backups: the backups stay listed and the button stays enabled', async () => {
    vi.spyOn(api, 'backup').mockRejectedValue(new Error('Server unreachable'))
    vi.spyOn(api, 'backupCopies').mockResolvedValue(COPIES)
    const w = await view()
    expect(w.findAll('.copy')).toHaveLength(2)
    expect(w.find('button.open-folder').attributes('disabled')).toBeUndefined()
    expect(w.find('.error-text').exists()).toBe(false)
  })

  it('reads the state again when the sub-tab comes back: a folder set meanwhile enables the button', async () => {
    const state = vi
      .spyOn(api, 'backup')
      .mockResolvedValueOnce({ dir: '', dirExists: false } as BackupOverview)
      .mockResolvedValueOnce(BACKUP)
    vi.spyOn(api, 'backupCopies').mockResolvedValue([])
    const shown = ref(true)
    const Host = defineComponent(() => () => h(KeepAlive, null, [shown.value ? h(BackupRestore) : h('p')]))
    const w = mount(Host)
    await flushPromises()
    expect(w.find('button.open-folder').attributes('disabled')).toBeDefined()
    shown.value = false
    await flushPromises()
    shown.value = true
    await flushPromises()
    expect(state).toHaveBeenCalledTimes(2)
    expect(w.find('button.open-folder').attributes('disabled')).toBeUndefined()
    expect(w.find('button.open-folder').attributes('title')).toBeUndefined()
  })

  it('each dated backup has its 📂 button that opens its folder, without opening the backup', async () => {
    vi.spyOn(api, 'backupCopies').mockResolvedValue(COPIES)
    const read = vi.spyOn(api, 'backupCharacters')
    const open = vi.spyOn(api, 'openBackupCopyFolder').mockResolvedValue(undefined)
    const w = await view()
    const buttons = w.findAll('.copy-row button.open-copy-folder')
    expect(buttons).toHaveLength(2)
    expect(buttons[1].text()).toBe('📂')
    expect(buttons[1].classes()).toContain('ghost')
    expect(buttons[1].attributes('title')).toBe('Open the folder of the backup of Tuesday, December 1, 2026')
    expect(buttons[1].attributes('aria-label')).toBe('Open the folder of the backup of Tuesday, December 1, 2026')
    await buttons[1].trigger('click')
    await flushPromises()
    expect(open).toHaveBeenCalledWith('20261201-ROTW')
    expect(read).not.toHaveBeenCalled()
    expect(w.findAll('.copy')).toHaveLength(2)
  })

  it('a refused opening of a backup: the message of the backend above the list', async () => {
    vi.spyOn(api, 'backupCopies').mockResolvedValue(COPIES)
    vi.spyOn(api, 'openBackupCopyFolder').mockRejectedValue(
      new ApiError(404, 'NOT_FOUND', 'Backup not found: 20261216-ROTW'),
    )
    const w = await view()
    await w.find('button.open-copy-folder').trigger('click')
    await flushPromises()
    expect(w.find('.action-error.error-text').text()).toBe('Backup not found: 20261216-ROTW')
    expect(w.findAll('.copy')).toHaveLength(2)
  })
})

describe('deletion of a backup', () => {
  /** a list of two backups, and the reading that follows a deletion: the one of December 1 alone */
  function twoCopies() {
    return vi.spyOn(api, 'backupCopies').mockResolvedValueOnce(COPIES).mockResolvedValueOnce([COPIES[1]])
  }
  const deleteButtons = (w: Awaited<ReturnType<typeof view>>) => w.findAll('.copy-row button.delete-copy')

  it('each dated backup has its 🗑 button, icon only, that names the date', async () => {
    vi.spyOn(api, 'backupCopies').mockResolvedValue(COPIES)
    const w = await view()
    const buttons = deleteButtons(w)
    expect(buttons).toHaveLength(2)
    expect(buttons[0].text()).toBe('🗑')
    expect(buttons[0].classes()).toContain('ghost')
    expect(buttons[0].attributes('title')).toBe('Delete the backup of Wednesday, December 16, 2026')
    expect(buttons[0].attributes('aria-label')).toBe('Delete the backup of Wednesday, December 16, 2026')
  })

  it('asks for a confirmation that names the day and the Windows Recycle Bin, without opening the backup', async () => {
    vi.spyOn(api, 'backupCopies').mockResolvedValue(COPIES)
    const read = vi.spyOn(api, 'backupCharacters')
    const remove = vi.spyOn(api, 'deleteBackupCopy')
    const w = await view()
    await deleteButtons(w)[0].trigger('click')
    expect(dialog.current).toMatchObject({
      kind: 'confirm',
      title: 'Delete the backup of Wednesday, December 16, 2026?',
      message:
        'The backup of Wednesday, December 16, 2026 is sent to the Windows Recycle Bin, from where you can put it ' +
        'back by hand. Its characters can no longer be restored from this list.',
      okLabel: 'Delete',
      danger: true,
    })
    expect(remove).not.toHaveBeenCalled()
    expect(read).not.toHaveBeenCalled()
    expect(w.findAll('.copy')).toHaveLength(2)
  })

  it('in French: the confirmation and the button name the backup and the Recycle Bin', async () => {
    store.status = { ...store.status!, language: 'fr' }
    vi.spyOn(api, 'backupCopies').mockResolvedValue(COPIES)
    const w = await view()
    expect(deleteButtons(w)[1].attributes('title')).toBe('Supprimer le backup du mardi 1 décembre 2026')
    await deleteButtons(w)[1].trigger('click')
    expect(dialog.current).toMatchObject({
      title: 'Supprimer le backup du mardi 1 décembre 2026 ?',
      message:
        'Le backup du mardi 1 décembre 2026 est envoyé à la corbeille de Windows, d’où vous pouvez le remettre à la ' +
        'main. Ses personnages ne peuvent plus être restaurés depuis cette liste.',
      okLabel: 'Supprimer',
    })
  })

  it('confirmation refused: nothing is deleted nor read again', async () => {
    const read = twoCopies()
    const remove = vi.spyOn(api, 'deleteBackupCopy')
    const w = await view()
    await deleteButtons(w)[0].trigger('click')
    dialog.current!.resolve(null)
    await flushPromises()
    expect(remove).not.toHaveBeenCalled()
    expect(read).toHaveBeenCalledOnce()
    expect(w.findAll('.copy')).toHaveLength(2)
  })

  it('confirmed: sends the backup to the Recycle Bin, then reads the list again', async () => {
    const read = twoCopies()
    const remove = vi.spyOn(api, 'deleteBackupCopy').mockResolvedValue(undefined)
    const w = await view()
    await deleteButtons(w)[0].trigger('click')
    dialog.current!.resolve('ok')
    await flushPromises()
    expect(remove).toHaveBeenCalledWith('20261216-ROTW')
    expect(read).toHaveBeenCalledTimes(2)
    expect(w.findAll('.copy .date').map((d) => d.text())).toEqual(['Tuesday, December 1, 2026'])
    expect(w.find('.error-text').exists()).toBe(false)
  })

  it('a refusal: the message of the backend in place of the opening errors, cleared by the next success', async () => {
    vi.spyOn(api, 'backupCopies').mockResolvedValue(COPIES)
    const remove = vi
      .spyOn(api, 'deleteBackupCopy')
      .mockRejectedValueOnce(new ApiError(409, 'BACKUP_RUNNING', 'A backup is in progress.'))
      .mockResolvedValueOnce(undefined)
    const w = await view()
    await deleteButtons(w)[0].trigger('click')
    dialog.current!.resolve('ok')
    await flushPromises()
    expect(w.find('.action-error.error-text').text()).toBe('A backup is in progress.')
    expect(w.findAll('.copy')).toHaveLength(2)
    await deleteButtons(w)[0].trigger('click')
    dialog.current!.resolve('ok')
    await flushPromises()
    expect(remove).toHaveBeenCalledTimes(2)
    expect(w.find('.action-error').exists()).toBe(false)
  })

  it('refused during another deletion: the message of the backend, like the neighbouring refusals', async () => {
    vi.spyOn(api, 'backupCopies').mockResolvedValue(COPIES)
    vi.spyOn(api, 'deleteBackupCopy').mockRejectedValue(
      new ApiError(409, 'BACKUP_DELETION_RUNNING', 'A backup is being deleted.'),
    )
    const w = await view()
    await deleteButtons(w)[0].trigger('click')
    dialog.current!.resolve('ok')
    await flushPromises()
    expect(w.get('.action-error.error-text').text()).toBe('A backup is being deleted.')
    expect(w.findAll('.copy')).toHaveLength(2)
  })
})
