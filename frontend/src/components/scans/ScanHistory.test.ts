/** @module-tag component */
import { enableAutoUnmount, flushPromises, mount } from '@vue/test-utils'
import { afterEach, beforeEach, describe, expect, it, vi, type MockInstance } from 'vitest'
import { api } from '../../api'
import type { Lang } from '../../i18n'
import { newScans, scans } from '../../scans'
import { scanPage, scanRun, scanStatus } from '../../scans.fixture'
import { store } from '../../store'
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
    expect(headers(w)).toEqual(['Time', 'Trigger', 'Result', 'Content read (mode shown)', 'Duration'])
    expect(w.get('.counts-hint').text()).toBe(
      'The content read is that of the game mode shown during the scan. Changed and removed saves count every mode.',
    )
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
    expect(w.findAll('.result .changed').map((r) => r.text())).toEqual(['2 changed, 1 removed'])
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

  /** text on one line, without the spaces of the template */
  const text = (e: { text(): string }) => e.text().replace(/\s+/g, ' ')

  it('details a scan: the unreadable files with their reason, the others, then what was read and where', async () => {
    read.mockResolvedValue(
      scanPage([{ ...CHANGED, details: 'NEW\t/Azula\nERROR\tMules/Toto\tBad header\nREMOVED\t/Ancien\n…' }]),
    )
    const detail = (await view()).get('.files')
    expect([...detail.element.children].map((e) => e.classList[0])).toEqual(['problems', 'others', 'files-title'])
    // without the "/" of the root folder; "…": detail cut by the server
    expect(detail.findAll('.problems > li').map(text)).toEqual(['unreadable Mules/Toto — Bad header'])
    expect(detail.get('.problems .error-text').text()).toBe('— Bad header')
    expect(detail.findAll('.others > li').map(text)).toEqual(['added Azula', 'removed Ancien', '…'])
    expect(detail.findAll('.others > li').map((li) => li.classes())).toEqual([['new'], ['removed'], []])
    expect(text(detail.get('.files-title'))).toBe(
      '3 saves read from disk, 5 from the cache · Every save was counted again · /saves',
    )
  })

  it('has no list without a file to show, and says when no file changed', async () => {
    read.mockResolvedValue(scanPage([scanRun(2, { errorCount: 1, details: 'ERROR\t/Toto\tBad header' }), scanRun(1)]))
    const blocks = (await view()).findAll('.files').map((d) => [...d.element.children].map((e) => e.classList[0]))
    expect(blocks).toEqual([
      ['problems', 'files-title'],
      ['no-file', 'files-title'],
    ])
    const last = (await view()).findAll('.files')[1]
    expect(last.get('.no-file').text()).toBe('No save added, modified or removed.')
    expect(text(last.get('.files-title'))).toBe('0 saves read from disk, 4 from the cache · /saves')
  })

  it('opens the sheet of an owner that the Characters tab shows; the others are plain text', async () => {
    const stash = '/ModernSharedStashSoftCoreV2.d2i'
    scans.owners = { 'Mules/Toto': 'character', [stash]: 'stash' }
    const details = `ERROR\tMules/Toto\tBad header\nMODIFIED\t${stash}\nREMOVED\t/Ancien`
    read.mockResolvedValue(scanPage([scanRun(1, { details })]))
    store.navigate = null
    const w = await view()
    const links = w.findAll('.files .owner-link')
    expect(links.map((link) => link.text())).toEqual(['Mules/Toto', 'ModernSharedStashSoftCoreV2.d2i'])
    await links[0].trigger('click')
    expect(store.navigate).toEqual({ kind: 'character', id: 'Mules/Toto', itemId: undefined })
    await links[1].trigger('click')
    expect(store.navigate).toEqual({ kind: 'stash', id: stash, itemId: undefined })
    expect(w.get('.others li.removed .owner').text()).toBe('Ancien')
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
    expect(w.findAll('.others .status').map((s) => s.text())).toEqual(['BIZARRE', 'modified', 'counted again'])
  })

  it('is translated into French', async () => {
    store.status = scanStatus({ language: 'fr' })
    const w = await view()
    expect(w.get('.list-title').text()).toBe('Historique des scans')
    expect(headers(w)).toEqual(['Heure', 'Déclencheur', 'Résultat', 'Contenu lu (mode affiché)', 'Durée'])
    expect(w.get('.counts-hint').text()).toBe(
      'Le contenu lu est celui du mode de jeu affiché pendant le scan. '
        + 'Les sauvegardes modifiées et retirées sont celles de tous les modes.',
    )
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
      ' · Toutes les sauvegardes ont été recomptées · ',
    )
  })

  it('writes the statuses of the detail in French', async () => {
    store.status = scanStatus({ language: 'fr' })
    const details = 'ERROR\t/A\tErreur\nNEW\t/B\nMODIFIED\t/C\nREWRITTEN\t/D\nREMOVED\t/E'
    read.mockResolvedValue(scanPage([scanRun(2, { details }), scanRun(1)]))
    const w = await view()
    const statuses = w.findAll('.files .status').map((status) => status.text())
    expect(statuses).toEqual(['illisible', 'ajoutée', 'modifiée', 'recomptée', 'retirée'])
    expect(w.get('.no-file').text()).toBe('Aucune sauvegarde ajoutée, modifiée ou retirée.')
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

  it('tells an empty history, without the hint on the counts, headers nor pager', async () => {
    read.mockResolvedValue(scanPage([]))
    const w = await view()
    expect(w.get('.list-empty').text()).toBe('No scan recorded.')
    expect(w.find('ol.runs').exists()).toBe(false)
    expect(w.find('.counts-hint').exists()).toBe(false)
    expect(headers(w)).toEqual([])
    expect(w.find('.pager').exists()).toBe(false)
  })
})

describe('filter of the history', () => {
  const box = (w: W) => w.get<HTMLInputElement>('.filter input[type="checkbox"]')
  const words = (w: W) => [w.get('.filter label').text(), w.get('.filter .field-hint').text()]

  it('is a box above the list, not ticked at first, which says what it hides and what stays', async () => {
    const w = await view()
    expect(box(w).element.checked).toBe(false)
    expect(words(w)).toEqual(['Hide the unchanged scans', 'A scan with unreadable files stays in the list.'])
    expect(w.find('.window-body .filter').exists()).toBe(false)
    store.status = scanStatus({ language: 'fr' })
    expect(words(await view())).toEqual([
      'Masquer les scans inchangés',
      'Un scan avec des fichiers illisibles reste dans la liste.',
    ])
  })

  it('goes back to the first page when it is ticked or not, and the pager counts the scans left', async () => {
    read.mockImplementation(async (page, size, hidden) => scanPage([CHANGED], hidden ? 25 : 45, page, size))
    const w = await view()
    await w.get('.pager button[title="Last page"]').trigger('click')
    await flushPromises()
    expect(w.get('.pager').text()).toContain('41–45 of 45')
    await box(w).setValue(true)
    await flushPromises()
    expect(read).toHaveBeenLastCalledWith(0, 20, true)
    expect(w.get('.pager').text()).toContain('1–20 of 25')
    await box(w).setValue(false)
    await flushPromises()
    expect(read).toHaveBeenLastCalledWith(0, 20, false)
    expect(w.get('.pager').text()).toContain('1–20 of 45')
  })

  it('stays ticked when the interface is loaded again', async () => {
    await box(await view()).setValue(true)
    Object.assign(scans, newScans())
    expect(box(await view()).element.checked).toBe(true)
  })

  it('stays above a list left empty, which says that no scan has a change', async () => {
    read.mockImplementation(async (_page, _size, hidden) => scanPage(hidden ? [] : [scanRun(1)]))
    const w = await view()
    await box(w).setValue(true)
    await flushPromises()
    expect(w.get('.list-empty').text()).toBe('No recorded scan has a change.')
    expect(box(w).element.checked).toBe(true)
    expect(w.find('.pager').exists()).toBe(false)
    store.status = scanStatus({ language: 'fr' })
    await flushPromises()
    expect(w.get('.list-empty').text()).toBe('Aucun scan enregistré ne contient de changement.')
  })

  it('shows the error of the reading it asks', async () => {
    const w = await view()
    read.mockRejectedValue(new Error('History unreadable'))
    await box(w).setValue(true)
    await flushPromises()
    expect(toasts()).toEqual([['error', 'History unreadable']])
  })
})

describe('paging of the history', () => {
  it('changes page', async () => {
    read.mockResolvedValue(scanPage([scanRun(1)], 45))
    const w = await view()
    read.mockResolvedValue(scanPage([scanRun(2)], 45, 1))
    await w.get('.pager button[title="Next page"]').trigger('click')
    await flushPromises()
    expect(read).toHaveBeenLastCalledWith(1, 20, false)
    expect(w.get('.pager').text()).toContain('21–40 of 45')
  })

  it('changes the page size keeping the first line shown, and remembers it', async () => {
    read.mockResolvedValue(scanPage([scanRun(1)], 245))
    const w = await view()
    await w.get('.pager button[title="Last page"]').trigger('click')
    await flushPromises()
    expect(read).toHaveBeenLastCalledWith(12, 20, false)
    await w.get('.pager select').setValue('50')
    await flushPromises()
    expect(read).toHaveBeenLastCalledWith(4, 50, false)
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
      [2, 20, false],
      [1, 20, false],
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
