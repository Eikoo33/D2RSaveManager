import { beforeEach, describe, expect, expectTypeOf, it, vi } from 'vitest'
import { api, API_ERROR_CODES, ApiError, EXPORT_FORMATS, instantMs } from './api'
import type { ApiInstant, ChanceRoll, ExportFormat, PassiveChance, Status } from './api'
import { store } from './store'
// the contract of the API, read as text (Vite resolves the path from this file)
import contract from '../../doc/technical/openapi.yaml?raw'

/** simulated answer of the backend */
function reply(body: unknown, status = 200): Response {
  return new Response(typeof body === 'string' ? body : JSON.stringify(body), { status })
}

/** simulates fetch: each call answers `body`, and the URL and options received are kept */
function stubFetch(body: unknown = {}, status = 200) {
  return vi.spyOn(globalThis, 'fetch').mockImplementation(async () => reply(body, status))
}

/** method, URL and body (decoded) of the only call to fetch */
function sent(spy: ReturnType<typeof stubFetch>) {
  expect(spy).toHaveBeenCalledOnce()
  const [url, init] = spy.mock.calls[0] as [string, RequestInit]
  return { method: init.method, url, body: init.body === undefined ? undefined : JSON.parse(init.body as string) }
}

beforeEach(() => {
  store.status = { language: 'en' } as Status
})

describe('requests', { tags: ['unit'] }, () => {
  it('returns the JSON of the answer', async () => {
    stubFetch({ savesDir: '/saves', characterCount: 4 })
    await expect(api.status()).resolves.toEqual({ savesDir: '/saves', characterCount: 4 })
  })

  it('sends neither a body nor a JSON header without data', async () => {
    const spy = stubFetch()
    await api.folders()
    expect(spy).toHaveBeenCalledWith('/api/folders', { method: 'GET', headers: undefined, body: undefined })
  })

  it('accepts an answer without content (204)', async () => {
    vi.spyOn(globalThis, 'fetch').mockResolvedValue(new Response(null, { status: 204 }))
    await expect(api.openLogFolder()).resolves.toBeUndefined()
  })

  it('sends the data in JSON, with their header', async () => {
    const spy = stubFetch([])
    await api.createFolder('Runes')
    expect(spy).toHaveBeenCalledWith('/api/folders', {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: '{"name":"Runes"}',
    })
  })
})

describe('errors', { tags: ['unit'] }, () => {
  it('reports an unreachable backend, in the language of the interface', async () => {
    vi.spyOn(globalThis, 'fetch').mockRejectedValue(new TypeError('Failed to fetch'))
    const err = await api.status().catch((e) => e)
    expect(err).toBeInstanceOf(ApiError)
    expect([err.status, err.code, err.message]).toEqual([0, 'OFFLINE', 'Backend unreachable: is it running?'])
  })

  it('keeps the code and the message of the error returned by the backend', async () => {
    stubFetch({ code: 'GAME_RUNNING', message: 'The game is running' }, 409)
    const err = await api.move([{ folder: '', name: 'Azula' }], 'Mules').catch((e) => e)
    expect([err.status, err.code, err.message]).toEqual([409, 'GAME_RUNNING', 'The game is running'])
  })

  it('keeps the code and the message of an error that also carries its time', async () => {
    stubFetch({ code: 'NOT_FOUND', message: 'Character not found', timestamp: '2026-12-10T10:00:00.000Z' }, 404)
    const err = await api.stash('x').catch((e) => e)
    expect([err.status, err.code, err.message]).toEqual([404, 'NOT_FOUND', 'Character not found'])
  })

  it('keeps a generic code and a translated message for an incomplete JSON error', async () => {
    stubFetch({}, 404)
    const err = await api.stash('x').catch((e) => e)
    expect([err.status, err.code, err.message]).toEqual([404, 'ERROR', 'Error 404'])
  })

  it('does not keep a code alone: a body without a message is not an error of the API', async () => {
    stubFetch({ code: 'NOT_FOUND', timestamp: '2026-12-10T10:00:00.000Z' }, 404)
    const err = await api.stash('x').catch((e) => e)
    expect([err.status, err.code, err.message]).toEqual([404, 'ERROR', 'Error 404'])
  })

  it('keeps a generic code and a translated message for an error that is not JSON', async () => {
    stubFetch('<html>Bad Gateway</html>', 502)
    const err = await api.status().catch((e) => e)
    expect(err).toBeInstanceOf(ApiError)
    expect([err.status, err.code, err.message]).toEqual([502, 'ERROR', 'Error 502'])
  })

  it('translates the generic message into the language of the interface', async () => {
    store.status = { language: 'fr' } as Status
    stubFetch('<html>Bad Gateway</html>', 502)
    const err = await api.status().catch((e) => e)
    expect(err.message).toBe('Erreur 502')
  })
})

describe('routes', { tags: ['unit'] }, () => {
  it.each([
    ['status', () => api.status(), 'GET', '/api/status', undefined],
    ['spare', () => api.spare(), 'GET', '/api/spare', undefined],
    ['itemIds', () => api.itemIds('ber|jah é'), 'GET', '/api/items/ids?q=ber%7Cjah%20%C3%A9', undefined],
    ['rescan', () => api.rescan(), 'POST', '/api/rescan', undefined],
    ['settings', () => api.settings(), 'GET', '/api/settings', undefined],
    ['saveSettings', () => api.saveSettings({ muleRegex: '^M' }), 'PUT', '/api/settings', { muleRegex: '^M' }],
    ['scans', () => api.scans(), 'GET', '/api/scans?page=0&size=20', undefined],
    ['scans (page)', () => api.scans(3, 50), 'GET', '/api/scans?page=3&size=50', undefined],
    [
      'scans (without the unchanged ones)',
      () => api.scans(3, 50, true),
      'GET',
      '/api/scans?page=3&size=50&hideUnchanged=true',
      undefined,
    ],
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
      'backupCharacter (auras chosen)',
      () => api.backupCharacter('20261216-ROTW', '', 'Azula', { auras: 'mercenary:98' }),
      'GET',
      '/api/backup/copies/20261216-ROTW/character?folder=&name=Azula&auras=mercenary%3A98',
      undefined,
    ],
    [
      'backupCharacter (skills chosen)',
      () => api.backupCharacter('20261216-ROTW', '', 'Azula', { rightSkill1: 98 }),
      'GET',
      '/api/backup/copies/20261216-ROTW/character?folder=&name=Azula&rightSkill1=98',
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
    ['renameFolder (forced)', () => api.renameFolder('A', 'B', true), 'PATCH', '/api/folders/A', { newName: 'B', force: true }],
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
      'character (auras chosen)',
      () => api.character('', 'Azula', { auras: 'item:122,mercenary:98' }),
      'GET',
      '/api/character?folder=&name=Azula&auras=item%3A122%2Cmercenary%3A98',
      undefined,
    ],
    [
      'character (no aura counts)',
      () => api.character('', 'Azula', { auras: '' }),
      'GET',
      '/api/character?folder=&name=Azula&auras=',
      undefined,
    ],
    [
      'character (skills of the buttons chosen, Attack included)',
      () =>
        api.character('', 'Azula', {
          leftSkill1: 0,
          rightSkill1: 98,
          leftSkill2: 97,
          rightSkill2: 113,
        }),
      'GET',
      '/api/character?folder=&name=Azula&leftSkill1=0&rightSkill1=98&leftSkill2=97&rightSkill2=113',
      undefined,
    ],
    [
      'character (active skills chosen)',
      () => api.character('', 'Azula', { timedSkills: '149,138' }),
      'GET',
      '/api/character?folder=&name=Azula&timedSkills=149%2C138',
      undefined,
    ],
    [
      'character (skills that the items of the mercenary cast chosen)',
      () => api.character('', 'Azula', { mercenaryTimedSkills: '267i,278i' }),
      'GET',
      '/api/character?folder=&name=Azula&mercenaryTimedSkills=267i%2C278i',
      undefined,
    ],
    [
      'character (skill of the mercenary chosen)',
      () => api.character('', 'Azula', { mercenarySkill: 47 }),
      'GET',
      '/api/character?folder=&name=Azula&mercenarySkill=47',
      undefined,
    ],
    [
      'character (weapons in hand exchanged)',
      () => api.character('', 'Azula', { exchangedHands1: true, exchangedHands2: true }),
      'GET',
      '/api/character?folder=&name=Azula&exchangedHands1=true&exchangedHands2=true',
      undefined,
    ],
    [
      'backupCharacter (weapons in hand exchanged)',
      () => api.backupCharacter('20261216-ROTW', '', 'Azula', { exchangedHands2: true }),
      'GET',
      '/api/backup/copies/20261216-ROTW/character?folder=&name=Azula&exchangedHands2=true',
      undefined,
    ],
    [
      'character (what is not chosen is not sent)',
      () => api.character('', 'Azula', { auras: undefined, leftSkill1: undefined }),
      'GET',
      '/api/character?folder=&name=Azula',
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
      'previewItemMove (slot)',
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
      'previewItemMoveSeries (slots)',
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
      'logs (filters)',
      () => api.logs({ level: 'warn', category: 'git & co', lines: 400 }),
      'GET',
      '/api/logs?level=warn&category=git%20%26%20co&lines=400',
      undefined,
    ],
    [
      'logs (of the overlay)',
      () => api.logs({ source: 'overlay', level: 'info', lines: 200 }),
      'GET',
      '/api/logs?source=overlay&level=info&lines=200',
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
      () => api.favouritesToBuffer('Build #1', ['1a2b3c4d', '0badc0de']),
      'POST',
      '/api/favourites/Build%20%231/buffer',
      { entryIds: ['1a2b3c4d', '0badc0de'] },
    ],
    ['collection', () => api.collection(), 'GET', '/api/collection', undefined],
    ['global collection', () => api.collection({ which: 'global' }), 'GET', '/api/collection', undefined],
    ['dated collection', () => api.collection({ which: 'dated' }), 'GET', '/api/collection?which=dated', undefined],
    [
      'trophy',
      () => api.collection({ which: 'trophy', started: 1796083200000 }),
      'GET',
      '/api/collection?which=trophy&started=1796083200000',
      undefined,
    ],
    ['datedCollections', () => api.datedCollections(), 'GET', '/api/collection/dated', undefined],
    ['startDatedCollection', () => api.startDatedCollection(), 'POST', '/api/collection/dated', undefined],
    ['deleteDatedCollection', () => api.deleteDatedCollection(), 'DELETE', '/api/collection/dated', undefined],
    ['markCollectionSeen', () => api.markCollectionSeen(), 'POST', '/api/collection/seen', undefined],
    ['catalogue', () => api.catalogue('jah|"mal rune"'), 'GET', '/api/catalogue?q=jah%7C%22mal%20rune%22', undefined],
    ['reference', () => api.reference('unique:7'), 'GET', '/api/reference?key=unique%3A7', undefined],
    ['collectionCopies', () => api.collectionCopies(), 'GET', '/api/collection/copies', undefined],
    [
      'restoreCollection',
      () => api.restoreCollection('20261220-ROTW'),
      'POST',
      '/api/collection/restore',
      { day: '20261220-ROTW' },
    ],
    [
      'restoreCollection, with the choice of the dated collection',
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

  it('returns the view of the buffer read by the backend', async () => {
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

  it('puts only the parameters given in the item search, encoded', async () => {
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

describe('export of the inventory', { tags: ['unit'] }, () => {
  it('offers CSV, JSON and Excel', () => {
    expectTypeOf<ExportFormat>().toEqualTypeOf<'csv' | 'json' | 'xlsx'>()
    expect(EXPORT_FORMATS).toEqual(['csv', 'json', 'xlsx'])
  })

  it('gives the download URL of a format, without calling the backend', () => {
    const spy = stubFetch()
    expect(EXPORT_FORMATS.map((f) => api.exportUrl(f))).toEqual([
      '/api/items/export?format=csv',
      '/api/items/export?format=json',
      '/api/items/export?format=xlsx',
    ])
    expect(spy).not.toHaveBeenCalled()
  })
})

describe('export and import of the data', { tags: ['unit'] }, () => {
  it('gives the download URL of the export, without calling the backend', () => {
    const spy = stubFetch()
    expect(api.dataExportUrl()).toBe('/api/data/export')
    expect(spy).not.toHaveBeenCalled()
  })

  it.each([
    ['inspectDataImport', (f: Blob) => api.inspectDataImport(f), '/api/data/import/inspect'],
    ['importData', (f: Blob) => api.importData(f), '/api/data/import'],
  ] as const)('%s sends the zip as it is, as application/zip whatever its type', async (_n, call, url) => {
    const spy = stubFetch({})
    // a browser can name the type of a zip this way: the backend would refuse it (415)
    const file = new File([new Uint8Array([80, 75, 3, 4])], 'export.zip', { type: 'application/x-zip-compressed' })
    await call(file)
    expect(spy).toHaveBeenCalledWith(url, {
      method: 'POST',
      headers: { 'Content-Type': 'application/zip' },
      body: file,
    })
  })

  it.each(['keep', 'replace'] as const)('importData sends the choice "%s" of the dated collection', async (dated) => {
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

describe('dates of the backend', { tags: ['unit'] }, () => {
  it('reads an RFC 3339 UTC instant with milliseconds', () => {
    expectTypeOf<ApiInstant>().toEqualTypeOf<string>()
    expect(instantMs('2025-12-07T15:04:00.120Z')).toBe(1765119840120)
  })
})

/**
 * codes of the ErrorCode schema of the contract, without a YAML reader: the block starts at the line `    ErrorCode:`,
 * each code is a line `        - CODE` of its enum, the block ends at the next line indented by 4 spaces at most
 */
function contractErrorCodes(): string[] {
  const codes = contractSchema('ErrorCode').flatMap((line) => /^ {8}- ([A-Z_]+)/.exec(line)?.[1] ?? [])
  expect(codes, 'no code in the ErrorCode schema of openapi.yaml').not.toHaveLength(0)
  return codes
}

/** lines of a schema of the contract, from its name to the next schema */
function contractSchema(name: string): string[] {
  const lines = contract.split(/\r?\n/)
  const start = lines.indexOf(`    ${name}:`)
  expect(start, `${name} schema not found in openapi.yaml`).toBeGreaterThanOrEqual(0)
  const end = lines.findIndex((line, i) => i > start && /^ {0,4}\S/.test(line))
  return lines.slice(start + 1, end)
}
/** names of the bracketed list that follows `key`, in a schema */
const contractNames = (schema: string, key: string) =>
  contractSchema(schema)
    .flatMap((line) => new RegExp(`^ +${key}: \\[(.+)\\]$`).exec(line)?.[1].split(', ') ?? [])
    .sort()

describe('chances of the passive skills', { tags: ['integration'] }, () => {
  it('the front end knows exactly the fields and the kinds of the contract openapi.yaml', () => {
    // vue-tsc checks that these lists hold every field and every kind of the types
    // `weapon` is optional, so it is not in the required fields of the contract
    const chance: Record<Exclude<keyof PassiveChance, 'weapon'>, true> = { kind: true, value: true, text: true, rolls: true }
    const roll: Record<keyof ChanceRoll, true> = { chance: true, value: true, sources: true }
    const kinds: Record<PassiveChance['kind'], true> = {
      criticalStrike: true,
      thrownCriticalStrike: true,
      pierce: true,
    }
    expect(Object.keys(chance).sort()).toEqual(contractNames('PassiveChance', 'required'))
    expect(Object.keys(roll).sort()).toEqual(contractNames('ChanceRoll', 'required'))
    expect(Object.keys(kinds).sort()).toEqual(contractNames('PassiveChance', 'enum'))
  })
})

describe('error codes', { tags: ['integration'] }, () => {
  it('the front end knows exactly the codes of the contract openapi.yaml', () => {
    expect([...API_ERROR_CODES].sort()).toEqual(contractErrorCodes().sort())
  })
})
