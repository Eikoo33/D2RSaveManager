import { beforeEach, describe, expect, expectTypeOf, it, vi } from 'vitest'
import { api, API_ERROR_CODES, ApiError, EXPORT_FORMATS, instantMs } from './api'
import type { ApiInstant, ExportFormat, Status } from './api'
import { store } from './store'
// le contrat de l'API, lu comme texte (Vite résout le chemin depuis ce fichier)
import contract from '../../doc/technical/openapi.yaml?raw'

/** réponse simulée du backend */
function reply(body: unknown, status = 200): Response {
  return new Response(typeof body === 'string' ? body : JSON.stringify(body), { status })
}

/** simule fetch : chaque appel répond `body`, et l'on garde l'URL et les options reçues */
function stubFetch(body: unknown = {}, status = 200) {
  return vi.spyOn(globalThis, 'fetch').mockImplementation(async () => reply(body, status))
}

/** méthode, URL et corps (décodé) du seul appel à fetch */
function sent(spy: ReturnType<typeof stubFetch>) {
  expect(spy).toHaveBeenCalledOnce()
  const [url, init] = spy.mock.calls[0] as [string, RequestInit]
  return { method: init.method, url, body: init.body === undefined ? undefined : JSON.parse(init.body as string) }
}

beforeEach(() => {
  store.status = { language: 'en' } as Status
})

describe('requêtes', () => {
  it('renvoie le JSON de la réponse', async () => {
    stubFetch({ savesDir: '/saves', characterCount: 4 })
    await expect(api.status()).resolves.toEqual({ savesDir: '/saves', characterCount: 4 })
  })

  it("n'envoie ni corps ni en-tête JSON sans données", async () => {
    const spy = stubFetch()
    await api.folders()
    expect(spy).toHaveBeenCalledWith('/api/folders', { method: 'GET', headers: undefined, body: undefined })
  })

  it('accepte une réponse sans contenu (204)', async () => {
    vi.spyOn(globalThis, 'fetch').mockResolvedValue(new Response(null, { status: 204 }))
    await expect(api.openLogFolder()).resolves.toBeUndefined()
  })

  it('envoie les données en JSON, avec leur en-tête', async () => {
    const spy = stubFetch([])
    await api.createFolder('Runes')
    expect(spy).toHaveBeenCalledWith('/api/folders', {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: '{"name":"Runes"}',
    })
  })
})

describe('erreurs', () => {
  it("signale un backend injoignable, dans la langue de l'interface", async () => {
    vi.spyOn(globalThis, 'fetch').mockRejectedValue(new TypeError('Failed to fetch'))
    const err = await api.status().catch((e) => e)
    expect(err).toBeInstanceOf(ApiError)
    expect([err.status, err.code, err.message]).toEqual([0, 'OFFLINE', 'Backend unreachable: is it running?'])
  })

  it("reprend le code et le message de l'erreur renvoyée par le backend", async () => {
    stubFetch({ code: 'GAME_RUNNING', message: 'Le jeu est lancé' }, 409)
    const err = await api.move([{ folder: '', name: 'Azula' }], 'Mules').catch((e) => e)
    expect([err.status, err.code, err.message]).toEqual([409, 'GAME_RUNNING', 'Le jeu est lancé'])
  })

  it("reprend le code et le message d'une erreur qui porte aussi son horodatage", async () => {
    stubFetch({ code: 'NOT_FOUND', message: 'Personnage introuvable', timestamp: '2026-12-10T10:00:00.000Z' }, 404)
    const err = await api.stash('x').catch((e) => e)
    expect([err.status, err.code, err.message]).toEqual([404, 'NOT_FOUND', 'Personnage introuvable'])
  })

  it("garde un code générique et un message traduit pour une erreur JSON incomplète", async () => {
    stubFetch({}, 404)
    const err = await api.stash('x').catch((e) => e)
    expect([err.status, err.code, err.message]).toEqual([404, 'ERROR', 'Error 404'])
  })

  it("ne reprend pas un code seul : un corps sans message n'est pas une erreur de l'API", async () => {
    stubFetch({ code: 'NOT_FOUND', timestamp: '2026-12-10T10:00:00.000Z' }, 404)
    const err = await api.stash('x').catch((e) => e)
    expect([err.status, err.code, err.message]).toEqual([404, 'ERROR', 'Error 404'])
  })

  it("garde un code générique et un message traduit pour une erreur qui n'est pas du JSON", async () => {
    stubFetch('<html>Bad Gateway</html>', 502)
    const err = await api.status().catch((e) => e)
    expect(err).toBeInstanceOf(ApiError)
    expect([err.status, err.code, err.message]).toEqual([502, 'ERROR', 'Error 502'])
  })

  it("traduit le message générique dans la langue de l'interface", async () => {
    store.status = { language: 'fr' } as Status
    stubFetch('<html>Bad Gateway</html>', 502)
    const err = await api.status().catch((e) => e)
    expect(err.message).toBe('Erreur 502')
  })
})

describe('routes', () => {
  it.each([
    ['status', () => api.status(), 'GET', '/api/status', undefined],
    ['rescan', () => api.rescan(), 'POST', '/api/rescan', undefined],
    ['settings', () => api.settings(), 'GET', '/api/settings', undefined],
    ['saveSettings', () => api.saveSettings({ muleRegex: '^M' }), 'PUT', '/api/settings', { muleRegex: '^M' }],
    ['scans', () => api.scans(), 'GET', '/api/scans?page=0&size=20', undefined],
    ['scans (page)', () => api.scans(3, 50), 'GET', '/api/scans?page=3&size=50', undefined],
    ['backup', () => api.backup(), 'GET', '/api/backup', undefined],
    ['saveBackup', () => api.saveBackup({ enabled: true }), 'PUT', '/api/backup', { enabled: true }],
    ['runBackup', () => api.runBackup(), 'POST', '/api/backup/run', undefined],
    ['backupRuns', () => api.backupRuns(), 'GET', '/api/backup/runs?page=0&size=20', undefined],
    ['backupRuns (page)', () => api.backupRuns(2, 10), 'GET', '/api/backup/runs?page=2&size=10', undefined],
    ['backupCopies', () => api.backupCopies(), 'GET', '/api/backup/copies', undefined],
    [
      'backupCharacters',
      () => api.backupCharacters('20261216-ROTW'),
      'GET',
      '/api/backup/copies/20261216-ROTW/characters',
      undefined,
    ],
    [
      'backupCharacter',
      () => api.backupCharacter('20261216-ROTW', 'Mules #1', 'Azula'),
      'GET',
      '/api/backup/copies/20261216-ROTW/character?folder=Mules%20%231&name=Azula',
      undefined,
    ],
    [
      'restoreCharacter',
      () => api.restoreCharacter('20261216-ROTW', 'Mules #1', 'Azula'),
      'POST',
      '/api/backup/copies/20261216-ROTW/restore',
      { folder: 'Mules #1', name: 'Azula' },
    ],
    ['openBackupFolder', () => api.openBackupFolder(), 'POST', '/api/backup/open-folder', undefined],
    [
      'openBackupCopyFolder',
      () => api.openBackupCopyFolder('20261216-ROTW'),
      'POST',
      '/api/backup/copies/20261216-ROTW/open-folder',
      undefined,
    ],
    [
      'deleteBackupCopy',
      () => api.deleteBackupCopy('20261216-ROTW'),
      'DELETE',
      '/api/backup/copies/20261216-ROTW',
      undefined,
    ],
    ['folders', () => api.folders(), 'GET', '/api/folders', undefined],
    ['createFolder', () => api.createFolder('A'), 'POST', '/api/folders', { name: 'A' }],
    [
      'renameFolder',
      () => api.renameFolder('Mules & runes', 'B'),
      'PATCH',
      '/api/folders/Mules%20%26%20runes',
      { newName: 'B', force: false },
    ],
    ['renameFolder (forcé)', () => api.renameFolder('A', 'B', true), 'PATCH', '/api/folders/A', { newName: 'B', force: true }],
    ['deleteFolder', () => api.deleteFolder('a/b'), 'DELETE', '/api/folders/a%2Fb', undefined],
    ['characters', () => api.characters(), 'GET', '/api/characters', undefined],
    [
      'character',
      () => api.character('Mules #1', 'Azula'),
      'GET',
      '/api/character?folder=Mules%20%231&name=Azula',
      undefined,
    ],
    [
      'move',
      () => api.move([{ folder: '', name: 'Azula' }], 'Mules'),
      'POST',
      '/api/characters/move',
      { characters: [{ folder: '', name: 'Azula' }], target: 'Mules' },
    ],
    [
      'move (options)',
      () => api.move([], 'Neuf', { createTarget: true, force: true }),
      'POST',
      '/api/characters/move',
      { characters: [], target: 'Neuf', createTarget: true, force: true },
    ],
    ['stashes', () => api.stashes(), 'GET', '/api/stashes', undefined],
    ['stash', () => api.stash('Mules/Shared.d2i'), 'GET', '/api/stash?id=Mules%2FShared.d2i', undefined],
    ['set', () => api.set('set:12'), 'GET', '/api/set?key=set%3A12', undefined],
    ['unique', () => api.unique(42), 'GET', '/api/unique?id=42', undefined],
    [
      'runeword',
      () => api.runeword('Cœur & Âme', 'shield'),
      'GET',
      '/api/runeword?name=C%C5%93ur%20%26%20%C3%82me&category=shield',
      undefined,
    ],
    [
      'previewItemMove',
      () => api.previewItemMove('/Azula#3', { owner: '/Bob', place: 'inventory' }),
      'POST',
      '/api/items/move/preview',
      { itemId: '/Azula#3', destination: { owner: '/Bob', place: 'inventory' } },
    ],
    [
      'previewItemMove (emplacement)',
      () => api.previewItemMove('/Azula#3', { owner: '/Bob', place: 'mercenary', slot: 4 }),
      'POST',
      '/api/items/move/preview',
      { itemId: '/Azula#3', destination: { owner: '/Bob', place: 'mercenary', slot: 4 } },
    ],
    [
      'previewItemMoveSeries',
      () =>
        api.previewItemMoveSeries({ owner: '/Bob', place: 'inventory' }, [
          { itemId: '/Azula#3' },
          { itemId: '/Azula#5', cell: { x: 2, y: 1 } },
        ]),
      'POST',
      '/api/items/move/preview-series',
      {
        destination: { owner: '/Bob', place: 'inventory' },
        items: [{ itemId: '/Azula#3' }, { itemId: '/Azula#5', cell: { x: 2, y: 1 } }],
      },
    ],
    [
      'previewItemMoveSeries (emplacements)',
      () => api.previewItemMoveSeries({ owner: '/Bob', place: 'equipped', slot: 4 }, [{ itemId: '/Azula#3', slot: 1 }]),
      'POST',
      '/api/items/move/preview-series',
      { destination: { owner: '/Bob', place: 'equipped', slot: 4 }, items: [{ itemId: '/Azula#3', slot: 1 }] },
    ],
    [
      'moveItem',
      () => api.moveItem('/Azula#3', '0123456789abcdef', { owner: '/Shared.d2i', place: 'stash-tab-2' }),
      'POST',
      '/api/items/move',
      {
        itemId: '/Azula#3',
        contentHash: '0123456789abcdef',
        destination: { owner: '/Shared.d2i', place: 'stash-tab-2' },
      },
    ],
    ['buffer', () => api.buffer(), 'GET', '/api/buffer', undefined],
    ['addToBuffer', () => api.addToBuffer('/Eikar#4'), 'POST', '/api/buffer', { itemId: '/Eikar#4' }],
    [
      'removeFromBuffer',
      () => api.removeFromBuffer('/Eikar.d2s|character|1012-1034|4104371330|e83120aeac99aa76'),
      'POST',
      '/api/buffer/remove',
      { reference: '/Eikar.d2s|character|1012-1034|4104371330|e83120aeac99aa76' },
    ],
    ['clearBuffer', () => api.clearBuffer(), 'DELETE', '/api/buffer', undefined],
    ['logs', () => api.logs(), 'GET', '/api/logs', undefined],
    [
      'logs (filtres)',
      () => api.logs({ level: 'warn', category: 'git & co' }),
      'GET',
      '/api/logs?level=warn&category=git%20%26%20co',
      undefined,
    ],
    ['openLogFolder', () => api.openLogFolder(), 'POST', '/api/logs/open-folder', undefined],
    ['favourites', () => api.favourites(), 'GET', '/api/favourites', undefined],
    ['createFavouriteList', () => api.createFavouriteList('Runes'), 'POST', '/api/favourites', { name: 'Runes' }],
    [
      'renameFavouriteList',
      () => api.renameFavouriteList('Set & runes', 'Tal Rasha'),
      'PATCH',
      '/api/favourites/Set%20%26%20runes',
      { newName: 'Tal Rasha' },
    ],
    ['deleteFavouriteList', () => api.deleteFavouriteList('a/b'), 'DELETE', '/api/favourites/a%2Fb', undefined],
    [
      'addFavourite',
      () => api.addFavourite('Build #1', 'Eikar.d2s#1a2b3c4d'),
      'POST',
      '/api/favourites/Build%20%231/items',
      { itemId: 'Eikar.d2s#1a2b3c4d' },
    ],
    [
      'addFavourite at a position',
      () => api.addFavourite('Build #1', 'Eikar.d2s#1a2b3c4d', 0),
      'POST',
      '/api/favourites/Build%20%231/items',
      { itemId: 'Eikar.d2s#1a2b3c4d', position: 0 },
    ],
    [
      'removeFavourite',
      () => api.removeFavourite('Build #1', '1a2b3c4d'),
      'DELETE',
      '/api/favourites/Build%20%231/items/1a2b3c4d',
      undefined,
    ],
    [
      'favouritesToBuffer',
      () => api.favouritesToBuffer('Build #1'),
      'POST',
      '/api/favourites/Build%20%231/buffer',
      undefined,
    ],
    ['collection', () => api.collection(), 'GET', '/api/collection', undefined],
    ['collection globale', () => api.collection({ which: 'global' }), 'GET', '/api/collection', undefined],
    ['collection datée', () => api.collection({ which: 'dated' }), 'GET', '/api/collection?which=dated', undefined],
    [
      'trophée',
      () => api.collection({ which: 'trophy', started: 1796083200000 }),
      'GET',
      '/api/collection?which=trophy&started=1796083200000',
      undefined,
    ],
    ['datedCollections', () => api.datedCollections(), 'GET', '/api/collection/dated', undefined],
    ['startDatedCollection', () => api.startDatedCollection(), 'POST', '/api/collection/dated', undefined],
    ['deleteDatedCollection', () => api.deleteDatedCollection(), 'DELETE', '/api/collection/dated', undefined],
    ['markCollectionSeen', () => api.markCollectionSeen(), 'POST', '/api/collection/seen', undefined],
    ['collectionCopies', () => api.collectionCopies(), 'GET', '/api/collection/copies', undefined],
    [
      'restoreCollection',
      () => api.restoreCollection('20261220-ROTW'),
      'POST',
      '/api/collection/restore',
      { day: '20261220-ROTW' },
    ],
    [
      'restoreCollection, avec le choix de la collection datée',
      () => api.restoreCollection('20261220-ROTW', 'keep'),
      'POST',
      '/api/collection/restore',
      { day: '20261220-ROTW', dated: 'keep' },
    ],
  ] as const)('%s', async (_name, call, method, url, body) => {
    const spy = stubFetch()
    await call()
    expect(sent(spy)).toEqual({ method, url, body })
  })

  it('renvoie la vue du tampon lue par le backend', async () => {
    const view = {
      entries: [
        {
          reference: '/Eikar.d2s|character|1012-1034|4104371330|e83120aeac99aa76',
          name: 'Ruby Small Charm',
          itemId: '/Eikar#4',
          ownerId: '/Eikar',
          folder: '',
          location: 'inventory',
          locationLabel: 'Inventory',
          x: 2,
          y: 0,
          contentHash: 'e83120aeac99aa76',
        },
      ],
      removed: [{ name: 'Shako', reason: 'missing', message: 'The item is no longer in the saves.' }],
      unverified: [],
    }
    stubFetch(view, 201)
    await expect(api.addToBuffer('/Eikar#4')).resolves.toEqual(view)
  })

  it("ne met dans la recherche d'objets que les paramètres renseignés, encodés", async () => {
    const spy = stubFetch()
    await api.items({
      q: 'ber|jah',
      page: 0,
      eth: true,
      socketed: false,
      category: '',
      quality: null,
      owner: undefined,
      'mot clé': 'a&b',
    })
    expect(sent(spy).url).toBe('/api/items?q=ber%7Cjah&page=0&eth=true&mot%20cl%C3%A9=a%26b')
  })
})

describe("export de l'inventaire", () => {
  it('propose CSV, JSON et Excel', () => {
    expectTypeOf<ExportFormat>().toEqualTypeOf<'csv' | 'json' | 'xlsx'>()
    expect(EXPORT_FORMATS).toEqual(['csv', 'json', 'xlsx'])
  })

  it("donne l'URL de téléchargement d'un format, sans appeler le backend", () => {
    const spy = stubFetch()
    expect(EXPORT_FORMATS.map((f) => api.exportUrl(f))).toEqual([
      '/api/items/export?format=csv',
      '/api/items/export?format=json',
      '/api/items/export?format=xlsx',
    ])
    expect(spy).not.toHaveBeenCalled()
  })
})

describe('export et import des données', () => {
  it("donne l'URL de téléchargement de l'export, sans appeler le backend", () => {
    const spy = stubFetch()
    expect(api.dataExportUrl()).toBe('/api/data/export')
    expect(spy).not.toHaveBeenCalled()
  })

  it.each([
    ['inspectDataImport', (f: Blob) => api.inspectDataImport(f), '/api/data/import/inspect'],
    ['importData', (f: Blob) => api.importData(f), '/api/data/import'],
  ] as const)('%s envoie le zip tel quel, en application/zip quel que soit son type', async (_n, call, url) => {
    const spy = stubFetch({})
    // un navigateur peut nommer ainsi le type d'un zip : le backend le refuserait (415)
    const file = new File([new Uint8Array([80, 75, 3, 4])], 'export.zip', { type: 'application/x-zip-compressed' })
    await call(file)
    expect(spy).toHaveBeenCalledWith(url, {
      method: 'POST',
      headers: { 'Content-Type': 'application/zip' },
      body: file,
    })
  })

  it.each(['keep', 'replace'] as const)("importData envoie le choix « %s » de la collection datée", async (dated) => {
    const spy = stubFetch({})
    const file = new File([new Uint8Array([80, 75, 3, 4])], 'export.zip')
    await api.importData(file, dated)
    expect(spy).toHaveBeenCalledWith(`/api/data/import?dated=${dated}`, {
      method: 'POST',
      headers: { 'Content-Type': 'application/zip' },
      body: file,
    })
  })
})

describe('dates du backend', () => {
  it('lit un instant RFC 3339 UTC à millisecondes', () => {
    expectTypeOf<ApiInstant>().toEqualTypeOf<string>()
    expect(instantMs('2025-12-07T15:04:00.120Z')).toBe(1765119840120)
  })
})

/**
 * codes du schéma ErrorCode du contrat, sans lecteur YAML : le bloc commence à la ligne `    ErrorCode:`,
 * chaque code est une ligne `        - CODE` de son enum, le bloc finit à la ligne suivante indentée d'au plus 4 espaces
 */
function contractErrorCodes(): string[] {
  const lines = contract.split(/\r?\n/)
  const start = lines.indexOf('    ErrorCode:')
  expect(start, 'schéma ErrorCode introuvable dans openapi.yaml').toBeGreaterThanOrEqual(0)
  const end = lines.findIndex((line, i) => i > start && /^ {0,4}\S/.test(line))
  const codes = lines.slice(start + 1, end).flatMap((line) => /^ {8}- ([A-Z_]+)/.exec(line)?.[1] ?? [])
  expect(codes, 'aucun code dans le schéma ErrorCode de openapi.yaml').not.toHaveLength(0)
  return codes
}

describe("codes d'erreur", () => {
  it('le front connaît exactement les codes du contrat openapi.yaml', () => {
    expect([...API_ERROR_CODES].sort()).toEqual(contractErrorCodes().sort())
  })
})
