import { enableAutoUnmount, flushPromises, mount } from '@vue/test-utils'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { defineComponent, h, KeepAlive, ref } from 'vue'
import {
  api,
  ApiError,
  type BackupCopy,
  type BackupOverview,
  type CharacterInfo,
  type GameMode,
  type RestoreResult,
  type Status,
} from '../api'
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

/** état des sauvegardes : un dossier réglé et présent sur le disque */
const BACKUP = { dir: 'D:\\Backups', dirExists: true } as BackupOverview

/** mode affiché au départ, qui a des sauvegardes */
const EXPANSION: GameMode = { gameKind: 'expansion', hardcore: false }
/** statut lu : mode affiché Expansion, qui a des sauvegardes, interface dans la langue `language` */
const statusIn = (language: 'en' | 'fr') =>
  ({ language, muleRegex: '', gameMode: EXPANSION, gameModes: [EXPANSION] }) as Status

const text = (s: string) => s.replace(/\s+/g, ' ').trim()

beforeEach(() => {
  vi.restoreAllMocks()
  dialog.current = null
  // mode affiché qui a des sauvegardes (le cas d'un mode vide est testé à part)
  store.status = statusIn('en')
  vi.spyOn(api, 'backup').mockResolvedValue(BACKUP)
})

/** le sous-onglet, la fiche (testée à part) remplacée par un bouchon */
async function view() {
  const w = mount(BackupRestore, { global: { stubs: { CharacterDetail: true } } })
  await flushPromises()
  return w
}

describe('liste des copies', () => {
  it('liste les copies datées, la plus récente d’abord, avec leur date et leur nombre de personnages', async () => {
    vi.spyOn(api, 'backupCopies').mockResolvedValue(COPIES)
    const w = await view()
    expect(w.findAll('.copy').map((c) => [c.find('.date').text(), c.find('.count').text()])).toEqual([
      ['Wednesday, December 16, 2026', '3 characters'],
      ['Tuesday, December 1, 2026', '1 character'],
    ])
  })

  it('date les copies dans la langue de l’interface', async () => {
    store.status = { ...store.status!, language: 'fr' }
    vi.spyOn(api, 'backupCopies').mockResolvedValue(COPIES)
    const w = await view()
    expect(w.findAll('.copy').map((c) => [c.find('.date').text(), c.find('.count').text()])).toEqual([
      ['mercredi 16 décembre 2026', '3 personnages'],
      ['mardi 1 décembre 2026', '1 personnage'],
    ])
  })

  it('met 0 personnage au singulier en français, au pluriel en anglais', async () => {
    vi.spyOn(api, 'backupCopies').mockResolvedValue([{ day: '20261216-ROTW', date: '2026-12-16', characterCount: 0 }])
    expect((await view()).find('.copy .count').text()).toBe('0 characters')
    store.status = { ...store.status!, language: 'fr' }
    expect((await view()).find('.copy .count').text()).toBe('0 personnage')
  })

  it('sans dossier des copies : le message de l’API et un renvoi au sous-onglet Paramétrage', async () => {
    const message = 'No backup folder is set.'
    vi.spyOn(api, 'backupCopies').mockRejectedValue(new ApiError(400, 'BAD_REQUEST', message))
    const w = await view()
    expect(w.find('.error-text').text()).toBe(message)
    expect(w.find('.hint').text()).toBe('Choose the backup folder in the Settings sub-tab.')
    expect(w.findAll('.copy')).toHaveLength(0)
  })

  it('une autre erreur : son message seul', async () => {
    vi.spyOn(api, 'backupCopies').mockRejectedValue(new Error('Server unreachable'))
    const w = await view()
    expect(w.find('.error-text').text()).toBe('Server unreachable')
    expect(w.find('.hint').exists()).toBe(false)
  })

  it('aucune copie encore : un message', async () => {
    vi.spyOn(api, 'backupCopies').mockResolvedValue([])
    const w = await view()
    expect(w.find('.empty').text()).toBe('No backup yet: the dated backups appear here after the first backup.')
    expect(w.find('.error-text').exists()).toBe(false)
  })

  it('aucune copie dans un mode affiché sans aucune sauvegarde : le dit en nommant le mode', async () => {
    store.status = { ...store.status!, gameMode: { gameKind: 'rotw', hardcore: true }, gameModes: [EXPANSION] }
    vi.spyOn(api, 'backupCopies').mockResolvedValue([])
    const w = await view()
    expect(w.find('.empty').text()).toBe('No save in Reign of the Warlock, Hardcore.')
  })

  it('relit les copies à chaque retour sur le sous-onglet (le dossier des copies réglé entre-temps)', async () => {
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

  it('pendant la lecture : « Loading… »', async () => {
    vi.spyOn(api, 'backupCopies').mockReturnValue(new Promise(() => {}))
    const w = mount(BackupRestore)
    await flushPromises()
    expect(w.find('.empty').text()).toBe('Loading…')
  })
})

/** la vue ouverte sur les personnages de la copie du 16 décembre */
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

describe('personnages d’une copie', () => {
  it('un clic sur une copie montre ses personnages en cartes, les actifs puis chaque dossier d’archive', async () => {
    const { w, read } = await backupOpen()
    expect(read).toHaveBeenCalledWith('20261216-ROTW')
    expect(w.find('h2').text()).toBe('Backup of Wednesday, December 16, 2026')
    expect(w.findAll('.copy')).toHaveLength(0)
    expect(sections(w)).toEqual([
      ['Active characters (2)', ['Azula', 'Lydia']],
      ['Anciens (1)', ['Vieux']],
      ['Mules (1)', ['Rune']],
    ])
    // cartes en lecture seule : ni case à cocher ni glisser
    expect(w.find('.card input[type="checkbox"]').exists()).toBe(false)
    expect(w.find('.card').attributes('draggable')).toBe('false')
  })

  it('sans personnage actif, seulement les dossiers d’archive', async () => {
    const { w } = await backupOpen([MULE])
    expect(sections(w)).toEqual([['Mules (1)', ['Rune']]])
  })

  it('une copie sans personnage : un message', async () => {
    const { w } = await backupOpen([])
    expect(w.find('.empty').text()).toBe('No character in this backup.')
  })

  it('pendant la lecture : « Loading… »', async () => {
    vi.spyOn(api, 'backupCopies').mockResolvedValue(COPIES)
    vi.spyOn(api, 'backupCharacters').mockReturnValue(new Promise(() => {}))
    const w = await view()
    await w.findAll('.copy')[1].trigger('click')
    expect(w.find('h2').text()).toBe('Backup of Tuesday, December 1, 2026')
    expect(w.find('.empty').text()).toBe('Loading…')
  })

  it('une lecture refusée : le message de l’API', async () => {
    vi.spyOn(api, 'backupCopies').mockResolvedValue(COPIES)
    vi.spyOn(api, 'backupCharacters').mockRejectedValue(new ApiError(404, 'NOT_FOUND', 'Backup not found: 20261216'))
    const w = await view()
    await w.findAll('.copy')[0].trigger('click')
    await flushPromises()
    expect(w.find('.error-text').text()).toBe('Backup not found: 20261216')
    expect(w.findAll('.section')).toHaveLength(0)
  })

  it('« All backups » ramène à la liste des copies', async () => {
    const { w } = await backupOpen()
    const back = w.find('button.back')
    expect(back.text()).toBe('← All backups')
    expect(back.classes()).not.toContain('ghost')
    await back.trigger('click')
    expect(w.findAll('.copy')).toHaveLength(2)
    expect(w.find('.section').exists()).toBe(false)
  })
})

describe('réponses tardives d’une copie quittée', () => {
  /** une lecture des personnages dont la réponse (ou le refus) arrive à la main */
  function pending() {
    let resolve!: (c: CharacterInfo[]) => void
    let reject!: (e: Error) => void
    const promise = new Promise<CharacterInfo[]>((res, rej) => {
      resolve = res
      reject = rej
    })
    return { promise, resolve, reject }
  }

  /** ouvre la copie `first`, revient à la liste et ouvre la copie `second` : deux lectures en attente */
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

  it('la première réponse, arrivée après la seconde, ne remplace pas les personnages affichés', async () => {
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
    // la restauration prend la version affichée : celle de la copie du 1er décembre
    const restore = vi.mocked(api.restoreCharacter)
    await w.findAll('.card')[0].trigger('click')
    await w.find('.backup-banner button.restore').trigger('click')
    dialog.current!.resolve('ok')
    await flushPromises()
    expect(restore).toHaveBeenCalledWith('20261201-ROTW', 'Mules', 'Rune')
  })

  it('le refus tardif de la première lecture n’affiche pas d’erreur sur la copie affichée', async () => {
    const { w, a, b } = await reopened(0, 1)
    b.resolve([MULE])
    await flushPromises()
    a.reject(new ApiError(404, 'NOT_FOUND', 'Backup not found: 20261216'))
    await flushPromises()
    expect(w.find('.error-text').exists()).toBe(false)
    expect(sections(w)).toEqual([['Mules (1)', ['Rune']]])
  })

  it('la même copie rouverte : « Loading… » reste tant que la seconde lecture n’a pas répondu', async () => {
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

describe('fiche d’un personnage de la copie', () => {
  async function sheetOpen() {
    const opened = await backupOpen()
    await opened.w.findAll('.card')[1].trigger('click')
    return opened
  }

  it('un clic sur une carte ouvre sa fiche en lecture seule, sous le bandeau de la copie', async () => {
    const { w } = await sheetOpen()
    const detail = w.findComponent({ name: 'CharacterDetail' })
    expect(detail.props()).toMatchObject({ character: LYDIA, backupDay: '20261216-ROTW', folders: [] })
    expect(text(w.find('.backup-banner .label').text())).toBe('Backup of Wednesday, December 16, 2026')
    expect(w.find('.section').exists()).toBe(false)
  })

  it('« Characters of the backup » ramène aux cartes de la copie, sans les relire', async () => {
    const { w, read } = await sheetOpen()
    const back = w.find('button.back')
    expect(back.text()).toBe('← Characters of the backup')
    expect(back.classes()).not.toContain('ghost')
    await back.trigger('click')
    expect(w.findComponent({ name: 'CharacterDetail' }).exists()).toBe(false)
    expect(w.findAll('.section')).toHaveLength(3)
    expect(read).toHaveBeenCalledTimes(1)
  })

  it('la fermeture de la fiche (✕) ramène aussi aux cartes', async () => {
    const { w } = await sheetOpen()
    w.findComponent({ name: 'CharacterDetail' }).vm.$emit('close')
    await flushPromises()
    expect(w.findComponent({ name: 'CharacterDetail' }).exists()).toBe(false)
    expect(w.findAll('.section')).toHaveLength(3)
  })
})

describe('changement du mode affiché', () => {
  const ROTW = { gameKind: 'rotw', hardcore: false } as const
  /** copie du même jour, dans le dossier de Reign of the Warlock */
  const ROTW_COPY: BackupCopy = { day: '20261216-ROTW', date: '2026-12-16', characterCount: 1 }

  /** le mode affiché passe à Reign of the Warlock (bascule de l'en-tête) ; le backend n'en sert que `ROTW_COPY` */
  async function switchToRotw() {
    vi.mocked(api.backupCopies).mockResolvedValue([ROTW_COPY])
    store.status = { ...store.status!, gameMode: ROTW }
    await flushPromises()
  }

  it('relit la liste des copies, celles du nouveau mode', async () => {
    const copies = vi.spyOn(api, 'backupCopies').mockResolvedValue(COPIES)
    const w = await view()
    await switchToRotw()
    expect(copies).toHaveBeenCalledTimes(2)
    expect(w.findAll('.copy .date').map((d) => d.text())).toEqual(['Wednesday, December 16, 2026'])
  })

  it('ferme la copie ouverte, qui n’appartient plus au mode, sans relire ses personnages', async () => {
    const { w, read } = await backupOpen()
    await switchToRotw()
    expect(read).toHaveBeenCalledTimes(1)
    expect(w.find('.section').exists()).toBe(false)
    expect(w.findAll('.copy')).toHaveLength(1)
  })

  it('ferme aussi la fiche ouverte d’un personnage de la copie', async () => {
    const { w } = await backupOpen()
    await w.findAll('.card')[1].trigger('click')
    await switchToRotw()
    expect(w.findComponent({ name: 'CharacterDetail' }).exists()).toBe(false)
    expect(w.find('.backup-banner').exists()).toBe(false)
    expect(w.findAll('.copy')).toHaveLength(1)
  })

  it('une réponse tardive de la copie quittée n’en rouvre pas les personnages', async () => {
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

describe('restauration', () => {
  /** dossier de mise de côté, dans le dossier de données de l’application : un chemin Windows complet */
  const SET_ASIDE = 'C:\\Users\\player\\.d2r-save-manager\\set-aside\\20261216\\Lydia-143012'
  const RESULT: RestoreResult = {
    name: 'Lydia',
    folder: '',
    replaced: true,
    setAside: SET_ASIDE,
    files: ['Lydia.d2s'],
  }

  /** fiche de Lydia (actifs) ouverte depuis la copie du 16 décembre */
  async function sheetOpen() {
    const opened = await backupOpen()
    await opened.w.findAll('.card')[1].trigger('click')
    return opened.w
  }

  const restoreButton = (w: Awaited<ReturnType<typeof view>>) => w.find('.backup-banner button.restore')

  /** Restore pressé puis la confirmation acceptée */
  async function restoreConfirmed(w: Awaited<ReturnType<typeof view>>) {
    await restoreButton(w).trigger('click')
    dialog.current!.resolve('ok')
    await flushPromises()
  }

  it('un bouton Restore encadré, dans le bandeau de la copie', async () => {
    const w = await sheetOpen()
    expect(restoreButton(w).text()).toBe('Restore')
    expect(restoreButton(w).classes()).toContain('primary')
    expect(restoreButton(w).classes()).not.toContain('ghost')
  })

  it('demande confirmation, en expliquant le remplacement et la mise de côté', async () => {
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

  it('confirmation refusée : rien n’est restauré', async () => {
    const restore = vi.spyOn(api, 'restoreCharacter')
    const w = await sheetOpen()
    await restoreButton(w).trigger('click')
    dialog.current!.resolve(null)
    await flushPromises()
    expect(restore).not.toHaveBeenCalled()
    expect(w.find('.restored').exists()).toBe(false)
    expect(restoreButton(w).attributes('disabled')).toBeUndefined()
  })

  it('confirmée : restaure le personnage, nomme sa place et la mise de côté, rafraîchit les vues', async () => {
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

  it('le chemin de la mise de côté est un code à part, copiable tel quel', async () => {
    vi.spyOn(api, 'restoreCharacter').mockResolvedValue(RESULT)
    vi.spyOn(api, 'status').mockResolvedValue(statusIn('en'))
    const w = await sheetOpen()
    await restoreConfirmed(w)
    expect(w.findAll('.restored code.path').map((c) => c.text())).toEqual([SET_ASIDE])
  })

  it('en français : la confirmation et la mise de côté, avec le chemin complet', async () => {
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

  it('sans personnage remplacé, le dit ; le dossier d’archive est nommé', async () => {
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
  ])('refusée (%s) : le message de l’API, sans rafraîchissement', async (code, httpStatus, message) => {
    vi.spyOn(api, 'restoreCharacter').mockRejectedValue(new ApiError(httpStatus, code, message))
    const revision = store.revision
    const w = await sheetOpen()
    await restoreConfirmed(w)
    expect(w.find('.backup-banner ~ .error-text').text()).toBe(message)
    expect(w.find('.restored').exists()).toBe(false)
    expect(store.revision).toBe(revision)
    expect(restoreButton(w).attributes('disabled')).toBeUndefined()
  })

  it('le bouton est désactivé pendant la restauration', async () => {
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

  it('un refus puis un succès sur la même fiche : seul le succès reste affiché', async () => {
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

  it('un succès puis un refus sur la même fiche : seul le refus reste affiché', async () => {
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

  it('une nouvelle confirmation refusée garde le résultat de la restauration précédente', async () => {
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

  it('le message d’une restauration s’efface en ouvrant un autre personnage', async () => {
    vi.spyOn(api, 'restoreCharacter').mockRejectedValue(new ApiError(409, 'GAME_RUNNING', 'Game running'))
    const w = await sheetOpen()
    await restoreConfirmed(w)
    await w.find('button.back').trigger('click')
    await w.findAll('.card')[0].trigger('click')
    expect(w.find('.error-text').exists()).toBe(false)
  })
})

describe('ouverture du dossier de sauvegarde', () => {
  it('l’en-tête ouvre le dossier de sauvegarde dans l’Explorateur', async () => {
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

  it('un refus de l’ouverture : le message du backend, effacé au prochain essai réussi', async () => {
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

  it('aucun dossier réglé : le bouton de l’en-tête est désactivé et son infobulle dit pourquoi', async () => {
    vi.spyOn(api, 'backup').mockResolvedValue({ dir: '', dirExists: false } as BackupOverview)
    vi.spyOn(api, 'backupCopies').mockRejectedValue(new ApiError(400, 'BAD_REQUEST', 'No backup folder is set.'))
    const w = await view()
    const button = w.find('button.open-folder')
    expect(button.attributes('disabled')).toBeDefined()
    expect(button.attributes('title')).toBe('No backup folder is set: choose one in the Settings sub-tab.')
  })

  it('dossier réglé mais absent du disque : le bouton est désactivé et son infobulle le nomme', async () => {
    vi.spyOn(api, 'backup').mockResolvedValue({ dir: 'D:\\Backups', dirExists: false } as BackupOverview)
    vi.spyOn(api, 'backupCopies').mockResolvedValue([])
    const w = await view()
    const button = w.find('button.open-folder')
    expect(button.attributes('disabled')).toBeDefined()
    expect(button.attributes('title')).toBe('The backup folder D:\\Backups was not found on the disk.')
  })

  it('état des sauvegardes illisible : les copies restent listées et le bouton reste actif', async () => {
    vi.spyOn(api, 'backup').mockRejectedValue(new Error('Server unreachable'))
    vi.spyOn(api, 'backupCopies').mockResolvedValue(COPIES)
    const w = await view()
    expect(w.findAll('.copy')).toHaveLength(2)
    expect(w.find('button.open-folder').attributes('disabled')).toBeUndefined()
    expect(w.find('.error-text').exists()).toBe(false)
  })

  it('relit l’état au retour sur le sous-onglet : un dossier réglé entre-temps active le bouton', async () => {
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

  it('chaque copie datée a son bouton 📂 qui ouvre son dossier, sans ouvrir la copie', async () => {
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

  it('un refus de l’ouverture d’une copie : le message du backend au-dessus de la liste', async () => {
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

describe('suppression d’une copie', () => {
  /** liste de deux copies, et la relecture qui suit une suppression : celle du 1er décembre seule */
  function twoCopies() {
    return vi.spyOn(api, 'backupCopies').mockResolvedValueOnce(COPIES).mockResolvedValueOnce([COPIES[1]])
  }
  const deleteButtons = (w: Awaited<ReturnType<typeof view>>) => w.findAll('.copy-row button.delete-copy')

  it('chaque copie datée a son bouton 🗑, icône seule, qui nomme la date', async () => {
    vi.spyOn(api, 'backupCopies').mockResolvedValue(COPIES)
    const w = await view()
    const buttons = deleteButtons(w)
    expect(buttons).toHaveLength(2)
    expect(buttons[0].text()).toBe('🗑')
    expect(buttons[0].classes()).toContain('ghost')
    expect(buttons[0].attributes('title')).toBe('Delete the backup of Wednesday, December 16, 2026')
    expect(buttons[0].attributes('aria-label')).toBe('Delete the backup of Wednesday, December 16, 2026')
  })

  it('demande confirmation, en nommant le jour et la corbeille de Windows, sans ouvrir la copie', async () => {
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

  it('en français : la confirmation et le bouton nomment la copie et la corbeille', async () => {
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

  it('confirmation refusée : rien n’est supprimé ni relu', async () => {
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

  it('confirmée : envoie la copie à la corbeille, puis relit la liste', async () => {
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

  it('un refus : le message du backend à la place des erreurs d’ouverture, effacé au prochain essai réussi', async () => {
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

  it('refusée pendant une autre suppression : le message du backend, comme les refus voisins', async () => {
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
