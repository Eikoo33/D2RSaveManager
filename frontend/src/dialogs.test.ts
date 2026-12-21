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

/** attend que la boîte de dialogue s'affiche, puis donne la réponse de l'utilisateur (null : Annuler) */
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

describe('boîtes de dialogue', () => {
  it('demande une confirmation, avec le bouton « Confirm » par défaut', async () => {
    const result = confirmDialog('Titre', 'Texte')
    const shown = await answer('')
    expect(shown).toMatchObject({ kind: 'confirm', title: 'Titre', message: 'Texte', okLabel: 'Confirm', danger: false })
    expect(await result).toBe(true)
    expect(dialog.current).toBeNull()
  })

  it("renvoie false quand l'utilisateur annule une confirmation dangereuse", async () => {
    const result = confirmDialog('Supprimer', 'Sûr ?', 'Supprimer', true)
    expect(await answer(null)).toMatchObject({ okLabel: 'Supprimer', danger: true })
    expect(await result).toBe(false)
  })

  it('demande une saisie et renvoie le texte tapé', async () => {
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

  it('propose une saisie vide, avec le bouton « OK », par défaut', async () => {
    const result = promptDialog('Nom', 'Texte')
    expect(await answer(null)).toMatchObject({ value: '', okLabel: 'OK', placeholder: '' })
    expect(await result).toBeNull()
  })

  it("avertit, avec le seul bouton « OK », et se ferme quand l'utilisateur l'a lu", async () => {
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

describe("nom d'une place des sauvegardes", () => {
  it('nomme les personnages actifs pour le dossier vide, sinon cite le dossier', () => {
    expect(folderLabel('')).toBe('Active characters')
    expect(folderLabel('Mules')).toBe('“Mules”')
    store.status = { language: 'fr' } as Status
    expect(folderLabel('')).toBe('Personnages actifs')
    expect(folderLabel('Mules')).toBe('« Mules »')
  })
})

describe('déplacement de personnages', () => {
  it("archive les personnages qui ne sont pas déjà dans le dossier, puis l'annonce", async () => {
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

  it('restaure vers les personnages actifs, en créant le dossier si demandé', async () => {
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
  ])('accorde l’annonce au nombre de personnages déplacés, en %s vers « %s »', async (language, target, texts) => {
    store.status = { language } as Status
    // après le déplacement, le statut relu garde la langue
    status.mockResolvedValue({ language } as Status)
    vi.spyOn(api, 'move').mockResolvedValueOnce(moved('Azula')).mockResolvedValueOnce(moved('Azula', 'Bob'))
    const refs = [{ folder: 'Ailleurs', name: 'Azula' }]
    await moveCharacters(refs, target)
    await moveCharacters(refs, target)
    expect(toasts().map((t) => t[1])).toEqual(texts)
  })

  it('ne fait rien si tous les personnages sont déjà dans le dossier', async () => {
    const move = vi.spyOn(api, 'move')
    expect(await moveCharacters([{ folder: 'Mules', name: 'Azula' }], 'Mules')).toBe(false)
    expect(await moveCharacters([], 'Mules')).toBe(false)
    expect(move).not.toHaveBeenCalled()
  })

  it("affiche l'erreur d'un déplacement refusé", async () => {
    vi.spyOn(api, 'move').mockRejectedValue(new ApiError(409, 'TARGET_EXISTS', 'Azula existe déjà'))
    expect(await moveCharacters([{ folder: '', name: 'Azula' }], 'Mules')).toBe(false)
    expect(toasts()).toEqual([['error', 'Azula existe déjà']])
    expect(dialog.current).toBeNull()
    expect(store.revision).toBe(0)
  })

  describe('pendant que le jeu tourne', () => {
    const gameRunning = new ApiError(409, 'GAME_RUNNING', 'Le jeu est lancé')

    it('prévient, puis force le déplacement si on le confirme', async () => {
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

    it("ne déplace rien si l'utilisateur renonce", async () => {
      const move = vi.spyOn(api, 'move').mockRejectedValueOnce(gameRunning)
      const result = moveCharacters([{ folder: '', name: 'Azula' }], 'Mules')
      await answer(null)
      expect(await result).toBe(false)
      expect(move).toHaveBeenCalledOnce()
      expect(toasts()).toEqual([])
    })

    it("affiche l'erreur du déplacement forcé", async () => {
      vi.spyOn(api, 'move').mockRejectedValueOnce(gameRunning).mockRejectedValueOnce(new Error('Disque plein'))
      const result = moveCharacters([{ folder: '', name: 'Azula' }], 'Mules')
      await answer('')
      expect(await result).toBe(false)
      expect(toasts()).toEqual([['error', 'Disque plein']])
    })
  })
})

describe("création d'un dossier d'archive", () => {
  it('demande le nom, crée le dossier sans les espaces autour et renvoie son nom', async () => {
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

  it('ne crée rien si le nom est annulé ou vide', async () => {
    const create = vi.spyOn(api, 'createFolder')
    for (const value of [null, '', '   ']) {
      const result = createFolderInteractive()
      await answer(value)
      expect(await result).toBeNull()
    }
    expect(create).not.toHaveBeenCalled()
  })

  it("affiche l'erreur si le dossier ne peut pas être créé", async () => {
    vi.spyOn(api, 'createFolder').mockRejectedValue(new ApiError(409, 'EXISTS', 'Le dossier existe déjà'))
    const result = createFolderInteractive()
    await answer('Runes')
    expect(await result).toBeNull()
    expect(toasts()).toEqual([['error', 'Le dossier existe déjà']])
    expect(store.revision).toBe(0)
  })
})
