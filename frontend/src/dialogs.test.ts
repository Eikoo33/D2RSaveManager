/** @module-tag unit */
import { beforeEach, describe, expect, it, vi } from 'vitest'
import { api, ApiError, type MoveResult, type Status } from './api'
import {
  alertDialog,
  confirmDialog,
  createFolderInteractive,
  dialog,
  folderLabel,
  moveCharacters,
  promptDialog,
} from './dialogs'
import { store } from './store'

/** waits for the dialog to show, then gives the answer of the user (null: Cancel) */
async function answer(value: string | null) {
  await vi.waitFor(() => expect(dialog.current).not.toBeNull())
  const shown = { ...dialog.current! }
  dialog.current!.resolve(value)
  return shown
}

const toasts = () => store.toasts.map((t) => [t.kind, t.text])

const moved = (...names: string[]) => ({ moved: names.map((name) => ({ name }) as MoveResult) })

let status: ReturnType<typeof vi.spyOn>

beforeEach(() => {
  store.status = { language: 'en' } as Status
  store.toasts.splice(0)
  store.revision = 0
  dialog.current = null
  status = vi.spyOn(api, 'status').mockResolvedValue({ language: 'en' } as Status)
})

describe('dialogs', () => {
  it('asks for a confirmation, with the "Confirm" button by default', async () => {
    const result = confirmDialog('Titre', 'Texte')
    const shown = await answer('')
    expect(shown).toMatchObject({ kind: 'confirm', title: 'Titre', message: 'Texte', okLabel: 'Confirm', danger: false })
    expect(await result).toBe(true)
    expect(dialog.current).toBeNull()
  })

  it('returns false when the user cancels a dangerous confirmation', async () => {
    const result = confirmDialog('Supprimer', 'Sûr ?', 'Supprimer', true)
    expect(await answer(null)).toMatchObject({ okLabel: 'Supprimer', danger: true })
    expect(await result).toBe(false)
  })

  it('asks for an input and returns the typed text', async () => {
    const result = promptDialog('Nom', 'Nouveau nom', 'Ancien', 'Renommer', 'ex. Runes')
    expect(await answer('Nouveau')).toMatchObject({
      kind: 'prompt',
      value: 'Ancien',
      okLabel: 'Renommer',
      placeholder: 'ex. Runes',
      danger: false,
    })
    expect(await result).toBe('Nouveau')
  })

  it('offers an empty input, with the "OK" button, by default', async () => {
    const result = promptDialog('Nom', 'Texte')
    expect(await answer(null)).toMatchObject({ value: '', okLabel: 'OK', placeholder: '' })
    expect(await result).toBeNull()
  })

  it('warns, with the "OK" button only, and closes when the user has read it', async () => {
    const result = alertDialog('Jeu lancé', 'Quittez le jeu.')
    expect(await answer('')).toMatchObject({
      kind: 'alert',
      title: 'Jeu lancé',
      message: 'Quittez le jeu.',
      okLabel: 'OK',
    })
    await expect(result).resolves.toBeUndefined()
    expect(dialog.current).toBeNull()
  })
})

describe('name of a place of the saves', () => {
  it('names the active characters for the empty folder, otherwise quotes the folder', () => {
    expect(folderLabel('')).toBe('Active characters')
    expect(folderLabel('Mules')).toBe('“Mules”')
    store.status = { language: 'fr' } as Status
    expect(folderLabel('')).toBe('Personnages actifs')
    expect(folderLabel('Mules')).toBe('« Mules »')
  })
})

describe('moving characters', () => {
  it('archives the characters that are not in the folder yet, then announces it', async () => {
    const move = vi.spyOn(api, 'move').mockResolvedValue(moved('Azula', 'Bob'))
    const refs = [
      { folder: '', name: 'Azula' },
      { folder: 'Mules', name: 'Déjà' },
      { folder: '', name: 'Bob' },
    ]
    expect(await moveCharacters(refs, 'Mules')).toBe(true)
    expect(move).toHaveBeenCalledWith([refs[0], refs[2]], 'Mules', { createTarget: false, force: false })
    expect(toasts()).toEqual([['ok', 'Azula, Bob archived in “Mules”']])
    expect(store.revision).toBe(1)
    expect(status).toHaveBeenCalledOnce()
  })

  it('restores to the active characters, creating the folder if asked', async () => {
    const move = vi.spyOn(api, 'move').mockResolvedValue(moved('Azula'))
    expect(await moveCharacters([{ folder: 'Mules', name: 'Azula' }], '', true)).toBe(true)
    expect(move.mock.calls[0][2]).toEqual({ createTarget: true, force: false })
    expect(toasts()).toEqual([['ok', 'Azula restored to Active characters']])
  })

  it.each([
    ['en', 'Mules', ['Azula archived in “Mules”', 'Azula, Bob archived in “Mules”']],
    ['en', '', ['Azula restored to Active characters', 'Azula, Bob restored to Active characters']],
    ['fr', 'Mules', ['Azula archivé dans « Mules »', 'Azula, Bob archivés dans « Mules »']],
    ['fr', '', ['Azula restauré dans Personnages actifs', 'Azula, Bob restaurés dans Personnages actifs']],
  ])('agrees the announcement with the number of characters moved, in %s to "%s"', async (language, target, texts) => {
    store.status = { language } as Status
    // after the move, the status read again keeps the language
    status.mockResolvedValue({ language } as Status)
    vi.spyOn(api, 'move').mockResolvedValueOnce(moved('Azula')).mockResolvedValueOnce(moved('Azula', 'Bob'))
    const refs = [{ folder: 'Ailleurs', name: 'Azula' }]
    await moveCharacters(refs, target)
    await moveCharacters(refs, target)
    expect(toasts().map((t) => t[1])).toEqual(texts)
  })

  it('does nothing if all the characters are already in the folder', async () => {
    const move = vi.spyOn(api, 'move')
    expect(await moveCharacters([{ folder: 'Mules', name: 'Azula' }], 'Mules')).toBe(false)
    expect(await moveCharacters([], 'Mules')).toBe(false)
    expect(move).not.toHaveBeenCalled()
  })

  it('shows the error of a refused move', async () => {
    vi.spyOn(api, 'move').mockRejectedValue(new ApiError(409, 'TARGET_EXISTS', 'Azula existe déjà'))
    expect(await moveCharacters([{ folder: '', name: 'Azula' }], 'Mules')).toBe(false)
    expect(toasts()).toEqual([['error', 'Azula existe déjà']])
    expect(dialog.current).toBeNull()
    expect(store.revision).toBe(0)
  })

  describe('while the game is running', () => {
    const gameRunning = new ApiError(409, 'GAME_RUNNING', 'Le jeu est lancé')

    it('warns, then forces the move if it is confirmed', async () => {
      const move = vi.spyOn(api, 'move').mockRejectedValueOnce(gameRunning).mockResolvedValueOnce(moved('Azula'))
      const result = moveCharacters([{ folder: '', name: 'Azula' }], 'Mules')
      expect(await answer('')).toMatchObject({
        kind: 'confirm',
        title: 'Diablo II: Resurrected is running',
        okLabel: 'Move anyway',
        danger: true,
      })
      expect(await result).toBe(true)
      expect(move.mock.calls.map((c) => c[2])).toEqual([
        { createTarget: false, force: false },
        { createTarget: false, force: true },
      ])
      expect(toasts()).toEqual([['ok', 'Azula archived in “Mules”']])
    })

    it('moves nothing if the user gives up', async () => {
      const move = vi.spyOn(api, 'move').mockRejectedValueOnce(gameRunning)
      const result = moveCharacters([{ folder: '', name: 'Azula' }], 'Mules')
      await answer(null)
      expect(await result).toBe(false)
      expect(move).toHaveBeenCalledOnce()
      expect(toasts()).toEqual([])
    })

    it('shows the error of the forced move', async () => {
      vi.spyOn(api, 'move').mockRejectedValueOnce(gameRunning).mockRejectedValueOnce(new Error('Disque plein'))
      const result = moveCharacters([{ folder: '', name: 'Azula' }], 'Mules')
      await answer('')
      expect(await result).toBe(false)
      expect(toasts()).toEqual([['error', 'Disque plein']])
    })
  })
})

describe('creation of an archive folder', () => {
  it('asks for the name, creates the folder without the spaces around it and returns its name', async () => {
    const create = vi.spyOn(api, 'createFolder').mockResolvedValue([])
    const result = createFolderInteractive()
    expect(await answer('  Runes  ')).toMatchObject({
      kind: 'prompt',
      title: 'New archive folder',
      okLabel: 'Create',
      placeholder: 'e.g. Rune mules',
      value: '',
    })
    expect(await result).toBe('Runes')
    expect(create).toHaveBeenCalledWith('Runes')
    expect(toasts()).toEqual([['ok', 'Folder “Runes” created']])
    expect(store.revision).toBe(1)
  })

  it('creates nothing if the name is cancelled or empty', async () => {
    const create = vi.spyOn(api, 'createFolder')
    for (const value of [null, '', '   ']) {
      const result = createFolderInteractive()
      await answer(value)
      expect(await result).toBeNull()
    }
    expect(create).not.toHaveBeenCalled()
  })

  it('shows the error if the folder cannot be created', async () => {
    vi.spyOn(api, 'createFolder').mockRejectedValue(new ApiError(409, 'EXISTS', 'Le dossier existe déjà'))
    const result = createFolderInteractive()
    await answer('Runes')
    expect(await result).toBeNull()
    expect(toasts()).toEqual([['error', 'Le dossier existe déjà']])
    expect(store.revision).toBe(0)
  })
})
