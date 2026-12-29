/** @module-tag component */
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
  type Status,
} from '../../api'
import { backups, keepOverview, newBackups } from '../../backups'
import { dialog } from '../../dialogs'
import { store } from '../../store'
import BackupRestore from './BackupRestore.vue'
import BackButton from '../common/BackButton.vue'
import BinIcon from '../common/BinIcon.vue'
import CharacterRow from '../common/owner/CharacterRow.vue'
import FolderIcon from '../common/owner/FolderIcon.vue'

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
})

/** the window, in the page: the focus needs it */
async function view() {
  const w = mount(BackupRestore, { attachTo: document.body })
  await flushPromises()
  return w
}

describe('list of the backups', () => {
  it('leaves the reading of the state to the tab', async () => {
    const state = vi.spyOn(api, 'backup')
    vi.spyOn(api, 'backupCopies').mockResolvedValue(COPIES)
    await view()
    expect(state).not.toHaveBeenCalled()
  })

  it('leaves the opening of the whole backup folder to the state window', async () => {
    vi.spyOn(api, 'backupCopies').mockResolvedValue(COPIES)
    expect((await view()).text()).not.toContain('Open the backup folder')
  })

  it('lists the dated backups, the most recent first, with their date and their number of characters', async () => {
    vi.spyOn(api, 'backupCopies').mockResolvedValue(COPIES)
    const w = await view()
    expect(w.findAll('.copy').map((c) => [c.find('.date').text(), c.find('.count').text()])).toEqual([
      ['Wednesday, December 16, 2026', '3 characters'],
      ['Tuesday, December 1, 2026', '1 character'],
    ])
  })

  it('marks each backup as one that opens, before its folder and its bin', async () => {
    vi.spyOn(api, 'backupCopies').mockResolvedValue(COPIES)
    const w = await view()
    const marks = w.findAll('button.copy > .go')
    expect(marks.map((m) => [m.text(), m.attributes('aria-hidden')])).toEqual([
      ['›', 'true'],
      ['›', 'true'],
    ])
  })

  it('writes the game mode shown and the help line above the backups', async () => {
    store.status = { ...store.status!, gameMode: { gameKind: 'rotw', hardcore: false } }
    vi.spyOn(api, 'backupCopies').mockResolvedValue(COPIES)
    const w = await view()
    expect(w.find('.window-title').text()).toBe('Restore')
    expect(w.findAll('.mode-line span').map((s) => s.text())).toEqual(['Reign of the Warlock', 'Softcore'])
    expect(w.find('.help').text()).toBe('Click a backup to see its characters and restore one.')
  })

  it('writes the help line in French', async () => {
    store.status = statusIn('fr')
    vi.spyOn(api, 'backupCopies').mockResolvedValue(COPIES)
    const w = await view()
    expect(w.find('.help').text()).toBe('Cliquez sur un backup pour voir ses personnages et en restaurer un.')
  })

  it('without a backup to open, writes no help line', async () => {
    vi.spyOn(api, 'backupCopies').mockResolvedValue([])
    expect((await view()).find('.help').exists()).toBe(false)
  })

  it('names no game mode as long as the status is not read', async () => {
    store.status = null
    vi.spyOn(api, 'backupCopies').mockResolvedValue(COPIES)
    expect((await view()).find('.mode-line').exists()).toBe(false)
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

  it('without a backup folder: the message of the API and a pointer to the Settings window', async () => {
    const message = 'No backup folder is set.'
    vi.spyOn(api, 'backupCopies').mockRejectedValue(new ApiError(400, 'BAD_REQUEST', message))
    const w = await view()
    expect(w.find('.error-text').text()).toBe(message)
    expect(w.find('.hint').text()).toBe('Choose the backup folder in the Settings window.')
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

  it('reads the backups again each time the tab comes back (backup made meanwhile)', async () => {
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

  it('reads the backups again when a run ends, and only then', async () => {
    keepOverview(after(1))
    const read = vi.spyOn(api, 'backupCopies').mockResolvedValue(COPIES)
    const w = await view()
    keepOverview(after(1))
    await flushPromises()
    expect(read).toHaveBeenCalledTimes(1)
    read.mockResolvedValue([NEW_COPY, ...COPIES])
    keepOverview(after(2))
    await flushPromises()
    expect(read).toHaveBeenCalledTimes(2)
    expect(days(w)).toEqual([
      'Thursday, December 17, 2026',
      'Wednesday, December 16, 2026',
      'Tuesday, December 1, 2026',
    ])
  })

  it('reads the backups again when another backup folder is set, not when the state is first known', async () => {
    const read = vi.spyOn(api, 'backupCopies').mockResolvedValue(COPIES)
    const w = await view()
    keepOverview(after(1))
    await flushPromises()
    expect(read).toHaveBeenCalledTimes(1)
    read.mockResolvedValue([NEW_COPY])
    keepOverview({ ...after(1), dir: 'E:\\Copies' })
    await flushPromises()
    expect(read).toHaveBeenCalledTimes(2)
    expect(days(w)).toEqual(['Thursday, December 17, 2026'])
  })

  it('a run that ends while the tab is hidden: the backups are read once, when it comes back', async () => {
    keepOverview(after(1))
    const read = vi.spyOn(api, 'backupCopies').mockResolvedValue(COPIES)
    const shown = ref(true)
    mount(defineComponent(() => () => h(KeepAlive, null, [shown.value ? h(BackupRestore) : h('p')])))
    await flushPromises()
    shown.value = false
    await flushPromises()
    // answer of a “Back up now” asked before the tab was left
    keepOverview(after(2))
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
    .map((s) => [text(s.find('.section-title').text()), s.findAll('.character .name').map((n) => n.text())])

describe('characters of a backup', () => {
  it('a click on a backup shows its characters as rows, the active ones then each archive folder', async () => {
    const { w, read } = await backupOpen()
    expect(read).toHaveBeenCalledWith('20261216-ROTW')
    expect(w.find('.copy-day').text()).toBe('Backup of Wednesday, December 16, 2026')
    expect(w.findAll('.copy')).toHaveLength(0)
    expect(sections(w)).toEqual([
      ['Active characters (2)', ['Azula', 'Lydia']],
      ['Anciens (1)', ['Vieux']],
      ['Mules (1)', ['Rune']],
    ])
    // rows of the Characters tab; read-only: no drag (style.test.ts checks that their box is hidden)
    const rows = w.findAllComponents(CharacterRow)
    expect(rows.map((c) => text(c.text()))).toHaveLength(4)
    expect(text(rows[1].text())).toBe('LydiaSorceress · lvl 90')
    expect(rows.map((c) => c.attributes('draggable'))).toEqual(['false', 'false', 'false', 'false'])
    expect(w.findAll('.character > .go').map((m) => [m.text(), m.attributes('aria-hidden')])).toEqual(
      Array(4).fill(['›', 'true']),
    )
  })

  it('stays in the Restore window: title and game mode, then the way back, the day and a help line', async () => {
    const { w } = await backupOpen()
    expect(w.findAll('.window')).toHaveLength(1)
    expect(w.find('.window-title').text()).toBe('Restore')
    expect(w.findAll('.mode-line span').map((s) => s.text())).toEqual(['Expansion', 'Softcore'])
    expect(w.find('.copy-head button.back').exists()).toBe(true)
    expect(w.find('.help').text()).toBe('Click a character to see its sheet as it was that day, and restore it.')
  })

  it('writes the help line of the characters in French', async () => {
    store.status = statusIn('fr')
    const { w } = await backupOpen()
    expect(w.find('.help').text()).toBe('Cliquez sur un personnage pour voir sa fiche de ce jour-là et le restaurer.')
  })

  it('opens at the top of the characters, whatever the scroll of the list of the backups', async () => {
    vi.spyOn(api, 'backupCopies').mockResolvedValue(COPIES)
    vi.spyOn(api, 'backupCharacters').mockResolvedValue([AZULA])
    const w = await view()
    w.find('.window-body').element.scrollTop = 120
    await w.findAll('.copy')[1].trigger('click')
    await flushPromises()
    expect(w.find('.window-body').element.scrollTop).toBe(0)
  })

  it('without an active character, only the archive folders', async () => {
    const { w } = await backupOpen([MULE])
    expect(sections(w)).toEqual([['Mules (1)', ['Rune']]])
  })

  it('a backup without characters: a message', async () => {
    const { w } = await backupOpen([])
    expect(w.find('.empty').text()).toBe('No character in this backup.')
    expect(w.find('.help').exists()).toBe(false)
  })

  it('while reading: “Loading…”', async () => {
    vi.spyOn(api, 'backupCopies').mockResolvedValue(COPIES)
    vi.spyOn(api, 'backupCharacters').mockReturnValue(new Promise(() => {}))
    const w = await view()
    await w.findAll('.copy')[1].trigger('click')
    expect(w.find('.copy-day').text()).toBe('Backup of Tuesday, December 1, 2026')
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
    const back = w.getComponent(BackButton)
    expect(back.text()).toBe('All backups')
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
    const { w, a, b } = await reopened(0, 1)
    b.resolve([MULE])
    await flushPromises()
    a.resolve([AZULA, LYDIA])
    await flushPromises()
    expect(w.find('.copy-day').text()).toBe('Backup of Tuesday, December 1, 2026')
    expect(sections(w)).toEqual([['Mules (1)', ['Rune']]])
    // the sheet asked for is the one of the backup shown, of December 1
    await w.findAll('.character')[0].trigger('click')
    expect(w.emitted('open')).toEqual([[MULE, COPIES[1]]])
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

describe('opening of the sheet of a character', () => {
  it('a click on a row asks for its sheet in this backup, the characters stay as they were', async () => {
    const { w, read } = await backupOpen()
    const page = w.get('.window-body').element
    page.scrollTop = 120
    await w.findAll('.character')[1].trigger('click')
    expect(w.emitted('open')).toEqual([[LYDIA, COPIES[0]]])
    expect(sections(w)).toHaveLength(3)
    expect(w.get('.window-body').element).toBe(page)
    expect(page.scrollTop).toBe(120)
    expect(read).toHaveBeenCalledTimes(1)
  })

  it.each([
    ['Enter', false],
    [' ', true],
  ])('a row is a button for the keyboard: it takes the focus, and the key “%s” opens it', async (key, prevented) => {
    const { w } = await backupOpen()
    const row = w.findAll<HTMLElement>('.character')[1]
    expect(row.attributes('role')).toBe('button')
    row.element.focus()
    expect(document.activeElement).toBe(row.element)
    // Space would also scroll the list
    const press = new KeyboardEvent('keydown', { key, bubbles: true, cancelable: true })
    row.element.dispatchEvent(press)
    expect(press.defaultPrevented).toBe(prevented)
    expect(w.emitted('open')).toEqual([[LYDIA, COPIES[0]]])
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

describe('folder of a backup', () => {
  it('each dated backup has its folder button that opens its folder, without opening the backup', async () => {
    vi.spyOn(api, 'backupCopies').mockResolvedValue(COPIES)
    const read = vi.spyOn(api, 'backupCharacters')
    const open = vi.spyOn(api, 'openBackupCopyFolder').mockResolvedValue(undefined)
    const w = await view()
    const buttons = w.findAll('.copy-row button.open-copy-folder')
    expect(buttons).toHaveLength(2)
    // a folder drawn in the colour of the button
    expect(buttons[1].text()).toBe('')
    expect(buttons[1].findComponent(FolderIcon).exists()).toBe(true)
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

  it('each dated backup has its bin button, icon only, that names the date', async () => {
    vi.spyOn(api, 'backupCopies').mockResolvedValue(COPIES)
    const w = await view()
    const buttons = deleteButtons(w)
    expect(buttons).toHaveLength(2)
    expect(buttons[0].text()).toBe('')
    expect(buttons[0].findComponent(BinIcon).exists()).toBe(true)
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
