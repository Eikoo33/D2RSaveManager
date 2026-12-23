import { enableAutoUnmount, flushPromises, mount } from '@vue/test-utils'
import { afterEach, beforeEach, describe, expect, it, vi, type MockInstance } from 'vitest'
import { api } from '../api'
import type { Lang } from '../i18n'
import { newScans, scans } from '../scans'
import { scanPage, scanRun, scanStatus } from '../scans.fixture'
import { store } from '../store'
import ScanHistory from './ScanHistory.vue'

const CHANGED = scanRun(7, {
  startedAt: new Date(2026, 11, 7, 17, 20, 9).toISOString(),
  durationMs: 1530,
  triggerType: 'STARTUP',
  changed: true,
  writtenFiles: 2,
  removedFiles: 1,
  errorCount: 1,
  reparsedFiles: 3,
  cachedFiles: 5,
  fullRewrite: true,
  details: 'NEW\t/Azula\nERROR\tMules/Toto\tBad header\nREMOVED\t/Ancien\n…',
})

let read: MockInstance<typeof api.scans>

enableAutoUnmount(afterEach)

beforeEach(() => {
  localStorage.clear()
  Object.assign(scans, newScans())
  store.status = scanStatus()
  store.toasts.splice(0)
  read = vi.spyOn(api, 'scans').mockResolvedValue(scanPage([CHANGED, scanRun(6)]))
})

/** the history mounted on the page that the tab has read */
async function view() {
  await scans.runs.load()
  return mount(ScanHistory)
}
type W = Awaited<ReturnType<typeof view>>

const toasts = () => store.toasts.map((t) => [t.kind, t.text])
/** cells of each row, in the order of the page: time, trigger, result, content read, duration */
const rows = (w: W) => w.findAll('li.history-row').map((li) => li.findAll('summary > span').map((cell) => cell.text()))
/** headers of the columns */
const headers = (w: W) => w.findAll('.columns > span').map((header) => header.text())

describe('history of the scans', () => {
  it('sums up each scan under the headers: time, trigger, result, content read and duration', async () => {
    const w = await view()
    expect(w.get('.list-title').text()).toBe('Scan history')
    expect(w.find('.list-empty').exists()).toBe(false)
    expect(headers(w)).toEqual(['Time', 'Trigger', 'Result', 'Content read', 'Duration'])
    expect(rows(w)).toEqual([
      [
        '05:20:09 PM',
        'Startup',
        '2 changed, 1 removed · ⚠ 1 unreadable file',
        '3 characters · 1 stash · 1,234 items',
        '1.5 s',
      ],
      ['03:04:00 PM', 'Manual', 'unchanged', '3 characters · 1 stash · 1,234 items', '250 ms'],
    ])
    expect(w.findAll('li.history-row').map((li) => li.classes())).toEqual([
      ['history-row', 'error'],
      ['history-row', 'idle'],
    ])
    expect(w.findAll('.trigger-badge').map((b) => b.classes())).toEqual([
      ['badge', 'trigger-badge', 'startup'],
      ['badge', 'trigger-badge', 'manual'],
    ])
    expect(w.findAll('.result .ok').length).toBe(1)
    expect(w.find('.pager').text()).toContain('1–2 of 2')
  })

  it('writes the day once, above the first scan of that day', async () => {
    const at = (day: number, hour: number) => ({ startedAt: new Date(2026, 11, day, hour).toISOString() })
    read.mockResolvedValue(
      scanPage([scanRun(4, at(8, 0)), scanRun(3, at(7, 23)), scanRun(2, at(7, 9)), scanRun(1, at(5, 9))]),
    )
    const lines = (w: W) => w.findAll('.runs > li').map((li) => (li.classes('day') ? li : li.get('.when-col')).text())
    expect(lines(await view())).toEqual([
      '12/08/2026',
      '12:00:00 AM',
      '12/07/2026',
      '11:00:00 PM',
      '09:00:00 AM',
      '12/05/2026',
      '09:00:00 AM',
    ])
    store.status = scanStatus({ language: 'fr' })
    expect(lines(await view()).slice(0, 2)).toEqual(['08/12/2026', '00:00:00'])
  })

  it('lists the files of a scan: status, character without the "/" of the root, error, truncated detail', async () => {
    const [first, second] = (await view()).findAll('li.history-row')
    const title = (li: typeof first) => li.get('.files-title').text().replace(/\s+/g, ' ')
    expect(title(first)).toBe(
      '3 saves read from disk, 5 from the cache · All saves were rewritten · /saves',
    )
    expect(
      first.findAll('.files li').map((li) => [
        li.classes(),
        li.find('.status').exists() ? li.get('.status').text() : null,
        li.get('code').text(),
        li.find('.error-text').exists() ? li.get('.error-text').text() : null,
      ]),
    ).toEqual([
      [['new'], 'added', 'Azula', null],
      [['error'], 'unreadable', 'Mules/Toto', '— Bad header'],
      [['removed'], 'removed', 'Ancien', null],
      [[], null, '…', null],
    ])
    expect(title(second)).toBe('0 saves read from disk, 4 from the cache · /saves')
    expect(second.find('.files ul').exists()).toBe(false)
    expect(second.get('.files > .faint:last-child').text()).toBe('No file added, modified or removed.')
  })

  it('shows an unknown status or trigger as it is, and the label of the known ones', async () => {
    read.mockResolvedValue(
      scanPage([
        scanRun(1, { triggerType: 'FUTUR', details: 'BIZARRE\t/A\nMODIFIED\t/B\nREWRITTEN\t/C' }),
        scanRun(2, { triggerType: 'SCHEDULED' }),
        scanRun(3, { triggerType: 'CHANGE' }),
        scanRun(4, { triggerType: 'LIVE' }),
      ]),
    )
    const w = await view()
    expect(w.findAll('.trigger-badge').map((b) => b.text())).toEqual(['FUTUR', 'Automatic', 'Change', 'Continuous'])
    expect(w.findAll('.files li .status').map((s) => s.text())).toEqual(['BIZARRE', 'modified', 'rewritten'])
  })

  it('is translated into French', async () => {
    store.status = scanStatus({ language: 'fr' })
    const w = await view()
    expect(w.get('.list-title').text()).toBe('Historique des scans')
    expect(headers(w)).toEqual(['Heure', 'Déclencheur', 'Résultat', 'Contenu lu', 'Durée'])
    expect(rows(w)[1]).toEqual([
      '15:04:00',
      'Manuel',
      'inchangé',
      '3 personnages · 1 coffre · 1\u202f234 objets',
      '250 ms',
    ])
    expect(rows(w)[0][2]).toBe('2 modifiées, 1 retirée · ⚠ 1 fichier illisible')
    expect(rows(w)[0][4]).toBe('1,5 s')
    expect(w.get('li.history-row .files-title').text().replace(/\s+/g, ' ')).toContain(
      ' · Toutes les sauvegardes ont été réécrites · ',
    )
  })

  it.each([
    [
      'en',
      [
        '0 changed, 0 removed',
        '1 changed, 1 removed · ⚠ 1 unreadable file',
        '2 changed, 2 removed · ⚠ 2 unreadable files',
      ],
      [
        '0 saves read from disk, 0 from the cache · /saves',
        '1 save read from disk, 1 from the cache · /saves',
        '2 saves read from disk, 2 from the cache · /saves',
      ],
      ['0 characters · 0 stashes · 0 items', '1 character · 1 stash · 1 item', '2 characters · 2 stashes · 2 items'],
    ],
    [
      'fr',
      [
        '0 modifiée, 0 retirée',
        '1 modifiée, 1 retirée · ⚠ 1 fichier illisible',
        '2 modifiées, 2 retirées · ⚠ 2 fichiers illisibles',
      ],
      [
        '0 sauvegarde relue sur disque, 0 reprise du cache · /saves',
        '1 sauvegarde relue sur disque, 1 reprise du cache · /saves',
        '2 sauvegardes relues sur disque, 2 reprises du cache · /saves',
      ],
      [
        '0 personnage · 0 coffre · 0 objet',
        '1 personnage · 1 coffre · 1 objet',
        '2 personnages · 2 coffres · 2 objets',
      ],
    ],
  ])('agrees each number in %s: singular or plural', async (language, results, titles, contents) => {
    store.status = scanStatus({ language: language as Lang })
    const counted = (n: number) =>
      scanRun(n + 1, {
        changed: true,
        writtenFiles: n,
        removedFiles: n,
        errorCount: n,
        reparsedFiles: n,
        cachedFiles: n,
        characterCount: n,
        stashCount: n,
        itemCount: n,
      })
    read.mockResolvedValue(scanPage([0, 1, 2].map(counted)))
    const w = await view()
    expect(rows(w).map((r) => r[2])).toEqual(results)
    expect(w.findAll('.files-title').map((f) => f.text().replace(/\s+/g, ' '))).toEqual(titles)
    expect(rows(w).map((r) => r[3].replace(/\s+/g, ' '))).toEqual(contents)
  })

  it('tells an empty history, without headers nor pager', async () => {
    read.mockResolvedValue(scanPage([]))
    const w = await view()
    expect(w.get('.list-empty').text()).toBe('No scan recorded.')
    expect(w.find('ol.runs').exists()).toBe(false)
    expect(headers(w)).toEqual([])
    expect(w.find('.pager').exists()).toBe(false)
  })
})

describe('paging of the history', () => {
  it('changes page', async () => {
    read.mockResolvedValue(scanPage([scanRun(1)], 45))
    const w = await view()
    read.mockResolvedValue(scanPage([scanRun(2)], 45, 1))
    await w.get('.pager button[title="Next page"]').trigger('click')
    await flushPromises()
    expect(read).toHaveBeenLastCalledWith(1, 20)
    expect(w.get('.pager').text()).toContain('21–40 of 45')
  })

  it('changes the page size keeping the first line shown, and remembers it', async () => {
    read.mockResolvedValue(scanPage([scanRun(1)], 245))
    const w = await view()
    await w.get('.pager button[title="Last page"]').trigger('click')
    await flushPromises()
    expect(read).toHaveBeenLastCalledWith(12, 20)
    await w.get('.pager select').setValue('50')
    await flushPromises()
    expect(read).toHaveBeenLastCalledWith(4, 50)
    expect(localStorage.getItem('d2r.scanPageSize')).toBe('50')
  })

  it('goes back to the last page when the page asked is beyond the end', async () => {
    read.mockResolvedValue(scanPage([scanRun(1)], 45))
    const w = await view()
    // scans were deleted meanwhile: only 25 are left, page 3 no longer exists
    read.mockResolvedValueOnce(scanPage([], 25, 2)).mockResolvedValueOnce(scanPage([scanRun(9)], 25, 1))
    await w.get('.pager button[title="Last page"]').trigger('click')
    await flushPromises()
    expect(read.mock.calls.slice(1)).toEqual([
      [2, 20],
      [1, 20],
    ])
    expect(w.get('.pager').text()).toContain('21–25 of 25')
  })

  it('does not insist on an empty first page, even if the total says otherwise', async () => {
    read.mockResolvedValue(scanPage([], 3))
    const w = await view()
    expect(read).toHaveBeenCalledTimes(1)
    expect(w.get('.list-empty').text()).toBe('No scan recorded.')
  })

  it('shows the error of a change of page or of size', async () => {
    read.mockResolvedValue(scanPage([scanRun(1)], 45))
    const w = await view()
    read.mockRejectedValue(new Error('History unreadable'))
    await w.get('.pager button[title="Next page"]').trigger('click')
    await flushPromises()
    await w.get('.pager select').setValue('100')
    await flushPromises()
    expect(toasts()).toEqual([
      ['error', 'History unreadable'],
      ['error', 'History unreadable'],
    ])
  })
})
