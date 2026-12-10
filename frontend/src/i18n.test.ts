import { beforeEach, describe, expect, it } from 'vitest'
import type { Status } from './api'
import {
  formatBytes,
  formatDate,
  formatDuration,
  formatNumber,
  itemLang,
  lang,
  locale,
  SEARCH_EXAMPLES,
  t,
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

  it('reprend la dernière langue connue tant que le statut manque, le français par défaut', () => {
    expect(lang.value).toBe('fr')
    localStorage.setItem('lang', 'en')
    expect(lang.value).toBe('fr')
    settings('en')
    store.status = null
    expect(lang.value).toBe('en')
    localStorage.setItem('lang', 'de')
    settings('de')
    expect(lang.value).toBe('fr')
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
    expect(t('stats', { active: 3, archived: 2, items: 40 })).toBe('3 active · 2 archived · 40 items')
    settings('fr')
    expect(t('stats', { active: 3, archived: 2, items: 40 })).toBe('3 actifs · 2 archivés · 40 objets')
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

  it("décrit les objets dans la langue des objets, pas dans celle de l'interface", () => {
    settings('en', 'fr')
    expect(tItem('tip.socketed', { n: 4 })).toBe('Serti (4)')
    expect(t('tip.socketed', { n: 4 })).toBe('Socketed (4)')
  })

  it('propose des exemples de recherche dans chaque langue des objets', () => {
    expect(SEARCH_EXAMPLES.en).toContain('"all resistances"')
    expect(SEARCH_EXAMPLES.fr).toContain('"toutes les résistances"')
  })

  it("le premier exemple cherche l'unique Harlequin Crest, « Cimier arlequin » en français", () => {
    expect(SEARCH_EXAMPLES.en[0]).toBe('harlequin')
    expect(SEARCH_EXAMPLES.fr[0]).toBe('arlequin')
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
})
