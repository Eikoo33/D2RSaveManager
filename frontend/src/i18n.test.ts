import { beforeEach, describe, expect, it } from 'vitest'
import type { Status } from './api'
import {
  formatBytes,
  formatDate,
  formatDay,
  formatDays,
  formatDuration,
  formatNumber,
  itemLang,
  lang,
  LANGUAGES,
  locale,
  t,
  tCount,
  tItem,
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

describe("langue de l'interface", () => {
  it('suit le réglage du backend', () => {
    settings('en')
    expect([lang.value, locale.value]).toEqual(['en', 'en-US'])
    settings('fr')
    expect([lang.value, locale.value]).toEqual(['fr', 'fr-FR'])
  })

  it("reprend la dernière langue connue tant que le statut manque, l'anglais par défaut", () => {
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

describe('langue des objets', () => {
  it("suit son propre réglage, l'anglais par défaut", () => {
    expect(itemLang.value).toBe('en')
    settings('en', 'fr')
    expect(itemLang.value).toBe('fr')
    settings('fr', 'en')
    expect(itemLang.value).toBe('en')
    settings('fr', 'de')
    expect(itemLang.value).toBe('en')
  })
})

describe('traductions', () => {
  it("traduit dans la langue de l'interface et remplace chaque paramètre", () => {
    settings('en')
    expect(t('collection.found', { found: 3, total: 40, percent: '7%' })).toBe('3 / 40 found (7%)')
    settings('fr')
    expect(t('collection.found', { found: 3, total: 40, percent: '7 %' })).toBe('3 / 40 trouvés (7 %)')
    expect(t('folder.quoted', { name: 'Runes' })).toBe('« Runes »')
  })

  it('remplace un paramètre nul par du vide et laisse les autres accolades', () => {
    settings('en')
    expect(t('scan.last', { date: null })).toBe('Last scan: ')
    expect(t('scan.last')).toBe('Last scan: {date}')
    expect(t('scan.last', { autre: 1 })).toBe('Last scan: {date}')
  })

  it('renvoie la clé elle-même quand elle est inconnue', () => {
    settings('en')
    expect(t('scans.status.INCONNU' as Key)).toBe('scans.status.INCONNU')
    settings('fr')
    expect(t('scans.status.INCONNU' as Key)).toBe('scans.status.INCONNU')
  })

  it('prend la forme au singulier ou au pluriel selon le nombre : 0 au singulier en français seulement', () => {
    settings('en')
    expect([0, 1, 2].map((n) => tCount('backup.failed', n, { n }))).toEqual(['0 failures', '1 failure', '2 failures'])
    settings('fr')
    expect([0, 1, 2].map((n) => tCount('backup.failed', n, { n }))).toEqual(['0 échec', '1 échec', '2 échecs'])
  })

  it("décrit les objets dans la langue des objets, pas dans celle de l'interface", () => {
    settings('en', 'fr')
    expect(tItem('tip.socketed', { n: 4 })).toBe('Serti (4)')
    expect(t('tip.socketed', { n: 4 })).toBe('Socketed (4)')
  })

  it('propose des exemples de recherche dans chaque langue des objets', () => {
    expect(LANGUAGES.en.searchExamples).toContain('"all resistances"')
    expect(LANGUAGES.fr.searchExamples).toContain('"toutes les résistances"')
  })

  it("le premier exemple cherche l'unique Harlequin Crest, « Cimier arlequin » en français", () => {
    expect(LANGUAGES.en.searchExamples[0]).toBe('harlequin')
    expect(LANGUAGES.fr.searchExamples[0]).toBe('arlequin')
  })
})

/** paramètres `{nom}` d'un texte, triés */
const params = (s: string) => [...s.matchAll(/\{(\w+)\}/g)].map((m) => m[1]).sort()

describe('liste des langues', () => {
  it('donne pour chaque langue son nom dans sa propre langue et sa locale', () => {
    expect(Object.entries(LANGUAGES).map(([code, l]) => [code, l.name, l.locale])).toEqual([
      ['en', 'English', 'en-US'],
      ['fr', 'Français', 'fr-FR'],
    ])
  })

  it("traduit dans chaque langue toutes les clés de l'anglais, sans texte vide et avec les mêmes paramètres", () => {
    const reference = LANGUAGES.en.messages
    for (const [code, l] of Object.entries(LANGUAGES)) {
      expect(Object.keys(l.messages).sort(), code).toEqual(Object.keys(reference).sort())
      for (const [key, text] of Object.entries(l.messages)) {
        expect(text, `${code} ${key}`).not.toBe('')
        expect(params(text), `${code} ${key}`).toEqual(params(reference[key as Key]))
      }
    }
  })

  it('écrit chaque pluriel en entier, sans terminaison entre parenthèses comme « fichier(s) »', () => {
    // une parenthèse collée à une lettre et fermée après trois lettres au plus : (s), (es), (ies), (x), (e)…
    const bracketPlural = /\p{L}\(\p{L}{1,3}\)/u
    const found = Object.entries(LANGUAGES).flatMap(([code, l]) =>
      Object.entries(l.messages)
        .filter(([, text]) => bracketPlural.test(text))
        .map(([key, text]) => `${code} ${key}: ${text}`),
    )
    expect(found).toEqual([])
  })

  it('écrit le vrai nombre au singulier, jamais un « 1 » en dur (le français met aussi 0 au singulier)', () => {
    const found = Object.entries(LANGUAGES).flatMap(([code, l]) =>
      Object.entries(l.messages)
        .filter(([key, text]) => key.endsWith('One') && /\d/.test(text))
        .map(([key]) => `${code} ${key}`),
    )
    expect(found).toEqual([])
  })

  it('donne à chaque langue des exemples de recherche et quatre unités de taille', () => {
    for (const l of Object.values(LANGUAGES)) {
      expect(l.searchExamples.length).toBeGreaterThan(0)
      expect(l.byteUnits).toHaveLength(4)
    }
  })
})

describe('formats', () => {
  it('sépare les milliers selon la langue', () => {
    settings('en')
    expect(formatNumber(1234567)).toBe('1,234,567')
    settings('fr')
    expect(formatNumber(1234567)).toBe('1 234 567')
  })

  it("écrit la date et l'heure locales, rien pour une date absente", () => {
    const ms = new Date(2026, 11, 7, 15, 4).getTime()
    settings('fr')
    expect(formatDate(ms)).toBe('07/12/2026 15:04')
    settings('en')
    expect(formatDate(ms)).toBe('12/07/2026, 03:04 PM')
    expect(formatDate(0)).toBe('')
  })

  it('écrit un jour du calendrier sans heure, quel que soit le fuseau', () => {
    settings('fr')
    expect(formatDay('2026-12-07')).toBe('07/12/2026')
    settings('en')
    expect(formatDay('2026-12-07')).toBe('12/07/2026')
  })

  it("choisit l'unité de taille, avec une décimale au-delà de l'octet", () => {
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

  it("s'arrête au plus grand multiple connu", () => {
    settings('en')
    expect(formatBytes(2048 * 1024 ** 3)).toBe('2,048 GB')
  })

  it('écrit une durée en millisecondes sous la seconde, en secondes au-delà', () => {
    settings('fr')
    expect(formatDuration(850)).toBe('850 ms')
    expect(formatDuration(999)).toBe('999 ms')
    expect(formatDuration(1000)).toBe('1 s')
    expect(formatDuration(2440)).toBe('2,4 s')
    settings('en')
    expect(formatDuration(2440)).toBe('2.4 s')
  })

  it('écrit une longue durée en jours et en heures entières, arrondie vers le bas', () => {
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

  it('prend les unités de durée dans le dictionnaire de la langue', () => {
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
