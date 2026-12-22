import { enableAutoUnmount, flushPromises, mount } from '@vue/test-utils'
import { afterEach, beforeEach, describe, expect, it, vi, type MockInstance } from 'vitest'
import { api, type BackupRun, type RunPage, type Status } from '../api'
import { backups, causes, newBackups } from '../backups'
import { store } from '../store'
import BackupHistory from './BackupHistory.vue'
import source from './BackupHistory.vue?raw'

// the real module, its causes observable: a run with several of them can be described
vi.mock('../backups', async (importOriginal) => {
  const real = await importOriginal<typeof import('../backups')>()
  return { ...real, causes: vi.fn(real.causes) }
})

const NOW = new Date(2026, 11, 8, 9, 5, 7)

function run(id: number, over: Partial<BackupRun> = {}): BackupRun {
  return {
    id,
    startedAt: new Date(2026, 11, 8, 9, 5).toISOString(),
    durationMs: 250,
    triggerType: 'MANUAL',
    sourceDir: '/saves',
    targetDirs: ['/backups/20261208-ROTW'],
    createdFolder: false,
    copiedFiles: 0,
    unchangedFiles: 5,
    copiedBytes: 0,
    failedFiles: 0,
    copiedNames: null,
    error: null,
    gitStatus: null,
    gitCommit: null,
    gitMessage: null,
    ...over,
  }
}
const pageOf = (items: BackupRun[], total = items.length, page = 0, size = 20): RunPage<BackupRun> => ({
  items,
  total,
  page,
  size,
})

let runs: MockInstance<typeof api.backupRuns>

enableAutoUnmount(afterEach)

beforeEach(() => {
  localStorage.clear()
  Object.assign(backups, newBackups())
  store.status = { language: 'en' } as Status
  store.toasts.splice(0)
  runs = vi.spyOn(api, 'backupRuns').mockResolvedValue(pageOf([]))
})

/** the window mounted on the history that the tab has read */
async function view() {
  await backups.runs.load()
  return mount(BackupHistory)
}
type W = Awaited<ReturnType<typeof view>>

const toasts = () => store.toasts.map((t) => [t.kind, t.text])
const rows = (w: W) =>
  w.findAll('.history-row').map((li) => [
    li.get('.when-col').text(),
    li.get('.trigger-badge').text(),
    li.get('.target').text(),
    li.get('.result').text().replace(/\s+/g, ' '),
    li.get('.dur').text(),
  ])

describe('history of the backups', () => {
  it('sums up each backup: date, trigger, folder, result, git and duration', async () => {
    runs.mockResolvedValue(
      pageOf([
        run(9, {
          startedAt: NOW.toISOString(),
          durationMs: 1530,
          triggerType: 'DAILY',
          targetDirs: ['D:\\Backups\\20261208-ROTW', 'D:\\Backups\\20261208-EXPANSION-HC'],
          createdFolder: true,
          copiedFiles: 1234,
          copiedBytes: 1536,
          unchangedFiles: 2,
          copiedNames: 'Azula.d2s\nMules/Toto.d2s',
          gitStatus: 'PUSHED',
          gitCommit: 'abc1234',
        }),
        run(8, { triggerType: 'STARTUP', gitStatus: 'NOTHING' }),
        run(7, {
          triggerType: 'GAME_START',
          copiedFiles: 2,
          copiedBytes: 100,
          unchangedFiles: 3,
          failedFiles: 1,
          copiedNames: 'A.d2s\nB.d2s',
          error: 'C.d2s : locked',
          gitStatus: 'COMMITTED',
          gitCommit: 'def5678',
          gitMessage: 'No upstream branch: not pushed',
        }),
        run(6, { triggerType: 'GAME', unchangedFiles: 4, failedFiles: 1, error: 'D.d2s : locked' }),
        run(5, { triggerType: 'GAME_STOP', unchangedFiles: 0, error: 'Saves folder not found: /saves' }),
        run(4, { gitStatus: 'PUSHED' }),
        run(3, { gitStatus: 'ERROR', gitCommit: 'aaa1111', gitMessage: 'git push : rejected' }),
        run(2, { gitStatus: 'ERROR', gitMessage: 'git add : code 128' }),
      ]),
    )
    const w = await view()
    expect(rows(w)).toEqual([
      [
        '12/08/2026, 09:05 AM',
        'Daily',
        '20261208-ROTW, 20261208-EXPANSION-HC new folder',
        '1,234 files copied · 1.5 KB · 2 up to date git: abc1234 pushed',
        '1.5 s',
      ],
      [
        '12/08/2026, 09:05 AM',
        'Startup',
        '20261208-ROTW',
        'No change (5 files up to date) git: nothing to commit',
        '250 ms',
      ],
      [
        '12/08/2026, 09:05 AM',
        'Game launched',
        '20261208-ROTW',
        '2 files copied · 100 B · 3 up to date · 1 failure git: commit def5678',
        '250 ms',
      ],
      [
        '12/08/2026, 09:05 AM',
        'During the game',
        '20261208-ROTW',
        'No change (4 files up to date) · 1 failure',
        '250 ms',
      ],
      ['12/08/2026, 09:05 AM', 'Game closed', '20261208-ROTW', '', '250 ms'],
      ['12/08/2026, 09:05 AM', 'Manual', '20261208-ROTW', 'No change (5 files up to date) git: pushed', '250 ms'],
      [
        '12/08/2026, 09:05 AM',
        'Manual',
        '20261208-ROTW',
        'No change (5 files up to date) git: commit aaa1111, push failed',
        '250 ms',
      ],
      ['12/08/2026, 09:05 AM', 'Manual', '20261208-ROTW', 'No change (5 files up to date) git: error', '250 ms'],
    ])
    const items = w.findAll('.history-row')
    expect(items.map((li) => li.classes())).toEqual([
      ['history-row'],
      ['history-row', 'idle'],
      ['history-row', 'error'],
      ['history-row', 'error'],
      ['history-row', 'error'],
      ['history-row', 'idle'],
      ['history-row', 'idle'],
      ['history-row', 'idle'],
    ])
    expect(w.findAll('.trigger-badge').map((b) => b.classes()[2])).toEqual([
      'daily',
      'startup',
      'game_start',
      'game',
      'game_stop',
      'manual',
      'manual',
      'manual',
    ])
    expect(items[0].get('.target').attributes('title')).toBe(
      'D:\\Backups\\20261208-ROTW\nD:\\Backups\\20261208-EXPANSION-HC',
    )
    expect(w.findAll('.badge.git').map((b) => [b.classes()[2], b.attributes('title')])).toEqual([
      ['pushed', ''],
      ['nothing', ''],
      ['committed', 'No upstream branch: not pushed'],
      ['pushed', ''],
      ['error', 'git push : rejected'],
      ['error', 'git add : code 128'],
    ])
    expect(w.findAll('.result .error-text[title]').map((e) => e.attributes('title'))).toEqual([
      'C.d2s : locked',
      'D.d2s : locked',
    ])
    expect(w.findAll('details').map((d) => d.classes())).toEqual([
      [],
      ['plain'],
      [],
      ['plain'],
      ['plain'],
      ['plain'],
      [],
      [],
    ])
  })

  it('writes the cause of a failure on a second line of the row, without unfolding it', async () => {
    runs.mockResolvedValue(
      pageOf([
        run(3, { copiedFiles: 2, copiedNames: 'A.d2s\nB.d2s', failedFiles: 1, error: 'C.d2s: locked' }),
        run(2, { unchangedFiles: 0, error: 'Saves folder not found: /saves' }),
        run(1),
      ]),
    )
    const lines = (await view()).findAll('.history-row summary').map((row) => ({
      result: row.get('.result').text().replace(/\s+/g, ' '),
      causes: row.findAll('.history-cause').map((c) => c.text()),
    }))
    expect(lines).toEqual([
      { result: '2 files copied · 0 B · 5 up to date · 1 failure', causes: ['C.d2s: locked'] },
      // the whole run failed: its cause is written once
      { result: '', causes: ['Saves folder not found: /saves'] },
      { result: 'No change (5 files up to date)', causes: [] },
    ])
  })

  it('writes every cause of a run, one line each', async () => {
    vi.mocked(causes).mockReturnValueOnce(['C.d2s: locked', 'D.d2s: access denied'])
    runs.mockResolvedValue(pageOf([run(1, { failedFiles: 2, error: 'C.d2s: locked' })]))
    expect((await view()).findAll('summary > .history-cause').map((c) => c.text())).toEqual([
      'C.d2s: locked',
      'D.d2s: access denied',
    ])
  })

  it('gives the causes the whole width of a narrow row, whose third column is the duration', () => {
    const narrow = source.split('@media (max-width: 900px) {')[1].split('\n}')[0]
    expect(narrow).toContain('.history-cause {\n    grid-column: 1 / -1;')
  })

  it('in French, the trigger agrees with “backup”', async () => {
    store.status = { language: 'fr' } as Status
    runs.mockResolvedValue(pageOf([run(2, { triggerType: 'DAILY' }), run(1, { triggerType: 'MANUAL' })]))
    expect((await view()).findAll('.trigger-badge').map((b) => b.text())).toEqual(['Quotidien', 'Manuel'])
  })

  it.each([
    ['en', ['1 file copied · 1 B · 0 up to date · 1 failure', '2 files copied · 2 B · 0 up to date · 2 failures']],
    ['fr', ['1 fichier copié · 1 o · 0 à jour · 1 échec', '2 fichiers copiés · 2 o · 0 à jour · 2 échecs']],
  ])('agrees with the numbers of copied files and of failures in %s', async (language, texts) => {
    store.status = { language } as Status
    const counted = (n: number) => run(n, { copiedFiles: n, copiedBytes: n, unchangedFiles: 0, failedFiles: n })
    runs.mockResolvedValue(pageOf([counted(1), counted(2)]))
    expect(rows(await view()).map((r) => r[3])).toEqual(texts)
  })

  it.each([
    ['en', ['No change (0 files up to date)', 'No change (1 file up to date)', 'No change (2 files up to date)']],
    [
      'fr',
      [
        'Aucun changement (0 fichier à jour)',
        'Aucun changement (1 fichier à jour)',
        'Aucun changement (2 fichiers à jour)',
      ],
    ],
  ])('agrees with the number of up-to-date files of a backup without change in %s', async (language, texts) => {
    store.status = { language } as Status
    runs.mockResolvedValue(pageOf([0, 1, 2].map((n) => run(n + 1, { copiedFiles: 0, unchangedFiles: n }))))
    expect(rows(await view()).map((r) => r[3])).toEqual(texts)
  })

  it('a backup without a filled folder (no game mode had files): a dash, without a title', async () => {
    runs.mockResolvedValue(pageOf([run(1, { unchangedFiles: 0, targetDirs: [] })]))
    const target = (await view()).get('.history-row .target')
    expect(target.text()).toBe('—')
    expect(target.attributes('title')).toBeUndefined()
  })

  it('details a backup that unfolds: copied files, error and git message', async () => {
    runs.mockResolvedValue(
      pageOf([
        run(3, {
          targetDirs: ['/backups/20261208-ROTW', '/backups/20261208-EXPANSION'],
          copiedFiles: 2,
          copiedNames: 'A.d2s\nB.d2s',
          error: 'C.d2s : locked',
          failedFiles: 1,
          gitStatus: 'COMMITTED',
          gitCommit: 'def5678',
          gitMessage: 'No upstream branch: not pushed',
        }),
        run(2, { gitStatus: 'ERROR', gitMessage: 'git add : code 128' }),
      ]),
    )
    const [first, second] = (await view()).findAll('.history-row')
    expect(first.get('.files-title').text().replace(/\s+/g, ' ')).toBe('Copied files —')
    expect(first.findAll('.files .dirs li code').map((c) => c.text())).toEqual([
      '/backups/20261208-ROTW',
      '/backups/20261208-EXPANSION',
    ])
    expect(first.findAll('.files .names li code').map((c) => c.text())).toEqual(['A.d2s', 'B.d2s'])
    expect(first.get('.files > .error-text').text()).toBe('C.d2s : locked')
    expect(first.get('.git-msg').text()).toBe('No upstream branch: not pushed')
    expect(first.get('.git-msg').classes()).toContain('faint')
    expect(second.find('.files-title').exists()).toBe(false)
    expect(second.find('.files ul').exists()).toBe(false)
    expect(second.find('.files > .error-text:not(.git-msg)').exists()).toBe(false)
    expect(second.get('.git-msg').text()).toBe('git add : code 128')
    expect(second.get('.git-msg').classes()).toContain('error-text')
  })
})

describe('paging of the history', () => {
  it('changes the page', async () => {
    runs.mockResolvedValue(pageOf([run(1)], 45))
    const w = await view()
    expect(w.get('.pager').text()).toContain('1–20 of 45')
    runs.mockResolvedValue(pageOf([run(2)], 45, 1))
    await w.get('.pager button[title="Next page"]').trigger('click')
    await flushPromises()
    expect(runs).toHaveBeenLastCalledWith(1, 20)
    expect(w.get('.pager').text()).toContain('21–40 of 45')
  })

  it('changes the page size, keeps the first line shown visible, and remembers the size', async () => {
    runs.mockResolvedValue(pageOf([run(1)], 245))
    const w = await view()
    await w.get('.pager button[title="Last page"]').trigger('click')
    await flushPromises()
    expect(runs).toHaveBeenLastCalledWith(12, 20)
    await w.get('.pager select').setValue('50')
    await flushPromises()
    expect(runs).toHaveBeenLastCalledWith(4, 50)
    expect(localStorage.getItem('d2r.backupPageSize')).toBe('50')
  })

  it('goes back to the last page when the requested page is past the end', async () => {
    runs.mockResolvedValue(pageOf([run(1)], 45))
    const w = await view()
    // runs were deleted meanwhile: only 25 are left, page 3 no longer exists
    runs.mockResolvedValueOnce(pageOf([], 25, 2)).mockResolvedValueOnce(pageOf([run(9)], 25, 1))
    await w.get('.pager button[title="Last page"]').trigger('click')
    await flushPromises()
    expect(runs.mock.calls.slice(1)).toEqual([
      [2, 20],
      [1, 20],
    ])
    expect(w.get('.pager').text()).toContain('21–25 of 25')
  })

  it('does not insist on an empty first page, even if the total says otherwise', async () => {
    runs.mockResolvedValue(pageOf([], 3))
    const w = await view()
    expect(runs).toHaveBeenCalledTimes(1)
    expect(w.get('.list-empty').text()).toBe('No backup yet.')
  })

  it('shows the error of a change of page or of page size', async () => {
    runs.mockResolvedValue(pageOf([run(1)], 45))
    const w = await view()
    runs.mockRejectedValue(new Error('Base indisponible'))
    await w.get('.pager button[title="Next page"]').trigger('click')
    await flushPromises()
    await w.get('.pager select').setValue('100')
    await flushPromises()
    expect(toasts()).toEqual([
      ['error', 'Base indisponible'],
      ['error', 'Base indisponible'],
    ])
  })
})
