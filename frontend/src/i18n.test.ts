/** @module-tag unit */
import { beforeEach, describe, expect, it } from 'vitest'
import type { Status } from './api'
import {
  formatBytes,
  formatDate,
  formatDay,
  formatDays,
  formatDayOf,
  formatHour,
  formatTime,
  formatDuration,
  formatNumber,
  itemLang,
  lang,
  LANGUAGES,
  locale,
  t,
  tCount,
  tItem,
  tItemCount,
  type Key,
} from './i18n'
import { store } from './store'

function settings(language: string, itemLanguage?: string) {
  store.status = { language, itemLanguage } as Status
}

beforeEach(() => {
  store.status = null
  localStorage.clear()
})

describe('language of the interface', () => {
  it('follows the setting of the backend', () => {
    settings('en')
    expect([lang.value, locale.value]).toEqual(['en', 'en-US'])
    settings('fr')
    expect([lang.value, locale.value]).toEqual(['fr', 'fr-FR'])
  })

  it('takes the last known language while the status is missing, English by default', () => {
    expect(lang.value).toBe('en')
    localStorage.setItem('lang', 'fr')
    settings('fr')
    store.status = null
    expect(lang.value).toBe('fr')
    localStorage.setItem('lang', 'de')
    settings('de')
    expect(lang.value).toBe('en')
  })
})

describe('language of the items', () => {
  it('follows its own setting, English by default', () => {
    expect(itemLang.value).toBe('en')
    settings('en', 'fr')
    expect(itemLang.value).toBe('fr')
    settings('fr', 'en')
    expect(itemLang.value).toBe('en')
    settings('fr', 'de')
    expect(itemLang.value).toBe('en')
  })
})

describe('translations', () => {
  it('translates into the language of the interface and replaces each parameter', () => {
    settings('en')
    expect(t('collection.found', { found: 3, total: 40, percent: '7%' })).toBe('3 / 40 found (7%)')
    settings('fr')
    expect(t('collection.found', { found: 3, total: 40, percent: '7 %' })).toBe('3 / 40 trouvés (7 %)')
    expect(t('folder.quoted', { name: 'Runes' })).toBe('« Runes »')
  })

  it('replaces a null parameter by nothing and leaves the other braces', () => {
    settings('en')
    expect(t('scan.last', { date: null })).toBe('Last scan: ')
    expect(t('scan.last')).toBe('Last scan: {date}')
    expect(t('scan.last', { other: 1 })).toBe('Last scan: {date}')
  })

  it('returns the key itself when it is unknown', () => {
    settings('en')
    expect(t('scans.status.UNKNOWN' as Key)).toBe('scans.status.UNKNOWN')
    settings('fr')
    expect(t('scans.status.UNKNOWN' as Key)).toBe('scans.status.UNKNOWN')
  })

  it('takes the singular or the plural form by the number: 0 is singular in French only', () => {
    settings('en')
    expect([0, 1, 2].map((n) => tCount('backup.failed', n, { n }))).toEqual(['0 failures', '1 failure', '2 failures'])
    settings('fr')
    expect([0, 1, 2].map((n) => tCount('backup.failed', n, { n }))).toEqual(['0 échec', '1 échec', '2 échecs'])
  })

  it('describes the items in the language of the items, not in the one of the interface', () => {
    settings('en', 'fr')
    expect(tItem('tip.socketed', { n: 4 })).toBe('Serti (4)')
    expect(t('tip.socketed', { n: 4 })).toBe('Socketed (4)')
  })

  it('counts what describes an item with the plural rule of the language of the items', () => {
    const counted = () => [0, 1, 2].map((n) => tItemCount('badge.socketCount', n, { n }))
    settings('en', 'fr')
    expect(counted()).toEqual(['0 châsse', '1 châsse', '2 châsses'])
    settings('fr', 'en')
    expect(counted()).toEqual(['0 sockets', '1 socket', '2 sockets'])
  })

  it('offers search examples in each language of the items', () => {
    expect(LANGUAGES.en.searchExamples).toContain('"all resistances"')
    expect(LANGUAGES.fr.searchExamples).toContain('"toutes les résistances"')
  })

  it('searches the unique Harlequin Crest in the first example, « Cimier arlequin » in French', () => {
    expect(LANGUAGES.en.searchExamples[0]).toBe('harlequin')
    expect(LANGUAGES.fr.searchExamples[0]).toBe('arlequin')
  })
})

// the player is offline: nobody receives a copy
describe('texts about the copies', () => {
  it.each([
    ['en', /give away|\btrad(e|ed|ing)\b|\bsell|\bsold\b|part with/i],
    ['fr', /\bdonner|échang|\bvend/i],
    // `exchange`: the two weapons that the character sheet swaps, no item leaves
  ])('never speak of giving, selling nor trading them: %s', (language, words) => {
    settings(language)
    const keys = Object.keys(LANGUAGES.en.messages) as Key[]
    expect(keys.filter((key) => !key.startsWith('exchange.') && words.test(t(key)))).toEqual([])
  })
})

/** `{name}` parameters of a text, sorted */
const params = (s: string) => [...s.matchAll(/\{(\w+)\}/g)].map((m) => m[1]).sort()

describe('list of the languages', () => {
  it('gives each language its name in its own language and its locale', () => {
    expect(Object.entries(LANGUAGES).map(([code, l]) => [code, l.name, l.locale])).toEqual([
      ['en', 'English', 'en-US'],
      ['fr', 'Français', 'fr-FR'],
    ])
  })

  it('translates every English key into each language, without an empty text and with the same parameters', () => {
    const reference = LANGUAGES.en.messages
    for (const [code, l] of Object.entries(LANGUAGES)) {
      expect(Object.keys(l.messages).sort(), code).toEqual(Object.keys(reference).sort())
      for (const [key, text] of Object.entries(l.messages)) {
        expect(text, `${code} ${key}`).not.toBe('')
        expect(params(text), `${code} ${key}`).toEqual(params(reference[key as Key]))
      }
    }
  })

  it('writes each plural in full, without an ending between brackets such as "file(s)"', () => {
    // a bracket stuck to a letter and closed after three letters at most: (s), (es), (ies), (x), (e)…
    const bracketPlural = /\p{L}\(\p{L}{1,3}\)/u
    const found = Object.entries(LANGUAGES).flatMap(([code, l]) =>
      Object.entries(l.messages)
        .filter(([, text]) => bracketPlural.test(text))
        .map(([key, text]) => `${code} ${key}: ${text}`),
    )
    expect(found).toEqual([])
  })

  it('writes the real number in the singular, never a fixed "1" (0 is singular too in French)', () => {
    const found = Object.entries(LANGUAGES).flatMap(([code, l]) =>
      Object.entries(l.messages)
        .filter(([key, text]) => key.endsWith('One') && /\d/.test(text))
        .map(([key]) => `${code} ${key}`),
    )
    expect(found).toEqual([])
  })

  it('gives each language search examples and four size units', () => {
    for (const l of Object.values(LANGUAGES)) {
      expect(l.searchExamples.length).toBeGreaterThan(0)
      expect(l.byteUnits).toHaveLength(4)
    }
  })
})

describe('formats', () => {
  it('separates the thousands by the language', () => {
    settings('en')
    expect(formatNumber(1234567)).toBe('1,234,567')
    settings('fr')
    expect(formatNumber(1234567)).toBe('1 234 567')
  })

  it('writes the local date and time, nothing for a missing date', () => {
    const ms = new Date(2026, 11, 7, 15, 4).getTime()
    settings('fr')
    expect(formatDate(ms)).toBe('07/12/2026 15:04')
    settings('en')
    expect(formatDate(ms)).toBe('12/07/2026, 03:04 PM')
    expect(formatDate(0)).toBe('')
  })

  it('writes the local time with its seconds, and the local day, of an instant', () => {
    const ms = new Date(2026, 11, 7, 15, 4, 9).getTime()
    settings('fr')
    expect(formatTime(ms)).toBe('15:04:09')
    expect(formatHour(ms)).toBe('15:04')
    expect(formatDayOf(ms)).toBe('07/12/2026')
    settings('en')
    expect(formatTime(ms)).toBe('03:04:09 PM')
    expect(formatHour(ms)).toBe('03:04 PM')
    expect(formatDayOf(ms)).toBe('12/07/2026')
  })

  it('writes a calendar day without a time, whatever the time zone', () => {
    settings('fr')
    expect(formatDay('2026-12-07')).toBe('07/12/2026')
    settings('en')
    expect(formatDay('2026-12-07')).toBe('12/07/2026')
  })

  it('chooses the size unit, with one decimal above the byte', () => {
    settings('fr')
    expect(formatBytes(0)).toBe('0 o')
    expect(formatBytes(1023)).toBe('1 023 o')
    expect(formatBytes(1024)).toBe('1 Ko')
    expect(formatBytes(1280)).toBe('1,3 Ko')
    expect(formatBytes(5 * 1024 * 1024)).toBe('5 Mo')
    settings('en')
    expect(formatBytes(512)).toBe('512 B')
    expect(formatBytes(1536)).toBe('1.5 KB')
    expect(formatBytes(3 * 1024 ** 3)).toBe('3 GB')
  })

  it('stops at the largest known multiple', () => {
    settings('en')
    expect(formatBytes(2048 * 1024 ** 3)).toBe('2,048 GB')
  })

  it('writes a duration in milliseconds under one second, in seconds above', () => {
    settings('fr')
    expect(formatDuration(850)).toBe('850 ms')
    expect(formatDuration(999)).toBe('999 ms')
    expect(formatDuration(1000)).toBe('1 s')
    expect(formatDuration(2440)).toBe('2,4 s')
    settings('en')
    expect(formatDuration(2440)).toBe('2.4 s')
  })

  it('writes a long duration in days and whole hours, rounded down', () => {
    const hour = 3_600_000
    settings('en')
    expect(formatDays(hour - 1)).toBe('less than an hour')
    expect(formatDays(hour)).toBe('1 h')
    expect(formatDays(23 * hour + hour - 1)).toBe('23 h')
    expect(formatDays(24 * hour)).toBe('1 d')
    expect(formatDays(3 * 24 * hour + 5 * hour + 59 * 60_000)).toBe('3 d 5 h')
    settings('fr')
    expect(formatDays(0)).toBe("moins d'une heure")
    expect(formatDays(2 * 24 * hour)).toBe('2 j')
    expect(formatDays(1200 * 24 * hour + hour)).toBe('1\u202f200 j 1 h')
  })

  it('takes the duration units in the dictionary of the language', () => {
    settings('fr')
    const { 'duration.ms': ms, 'duration.s': s } = LANGUAGES.fr.messages
    try {
      LANGUAGES.fr.messages['duration.ms'] = '{n} msec'
      LANGUAGES.fr.messages['duration.s'] = '{n} sec'
      expect([formatDuration(850), formatDuration(2440)]).toEqual(['850 msec', '2,4 sec'])
    } finally {
      LANGUAGES.fr.messages['duration.ms'] = ms
      LANGUAGES.fr.messages['duration.s'] = s
    }
  })
})

describe('texts of the Transfer tab', () => {
  const texts = () => [
    t('buffer.note'),
    t('moveView.refusedHere'),
    t('pick.moveToOwner', { owner: 'Eikar' }),
    t('pick.moveToOwnerHint', { owner: 'Eikar' }),
  ]

  it('says where the items set aside stay, which grid refused a drop, and names the owner shown opposite', () => {
    settings('en')
    expect(texts()).toEqual([
      'Items set aside. They stay in their save until you drag them onto a grid.',
      'refused here',
      'Move to Eikar',
      'Open “Move to…” on Eikar',
    ])
    settings('fr')
    expect(texts()).toEqual([
      'Objets mis de côté. Ils restent dans leur sauvegarde tant que vous ne les glissez pas sur une grille.',
      'refusé ici',
      'Déplacer vers Eikar',
      'Ouvrir « Déplacer vers… » sur Eikar',
    ])
  })
})
