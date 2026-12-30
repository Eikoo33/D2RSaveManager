import { flushPromises, mount } from '@vue/test-utils'
import { beforeEach, describe, expect, it, vi } from 'vitest'
import { api, type CharacterRef, type FolderInfo, type MoveResult, type Status } from '../../api'
import { dialog } from '../../dialogs'
import { store } from '../../store'
import ButtonIcon from '../common/ButtonIcon.vue'
import FolderIcon from '../common/owner/FolderIcon.vue'
import FolderSidebar, { MULES_VIEW, PLAYED_VIEW, STASH_VIEW } from './FolderSidebar.vue'
import source from './FolderSidebar.vue?raw'

const folder = (name: string, characterCount = 0, active = false, holdsOtherModes = false) =>
  ({ name, label: active ? 'Active characters' : name, active, characterCount, holdsOtherModes }) as FolderInfo
const ACTIVE = folder('', 7, true)
const MULES = folder('Archives', 3)
const EMPTY = folder('Vide')
const FOLDERS = [ACTIVE, MULES, EMPTY]

type Props = { selected?: string; kindCounts?: { played: number; mules: number } | null; folders?: FolderInfo[] }
const sidebar = (p: Props = {}) =>
  mount(FolderSidebar, {
    props: {
      folders: p.folders ?? FOLDERS,
      selected: p.selected ?? '',
      stashCount: 4,
      kindCounts: p.kindCounts === undefined ? { played: 5, mules: 2 } : p.kindCounts,
    },
  })
type W = ReturnType<typeof sidebar>

/** each entry: label, count, state classes */
const entries = (w: W) =>
  w.findAll('li').map((li) => [
    li.get('.label').text(),
    li.get('.count').text(),
    ['active', 'drop'].filter((c) => li.classes(c)).join(' '),
  ])
const li = (w: W, label: string) => w.findAll('li').find((l) => l.get('.label').text() === label)!

/** fake DataTransfer: types announced and data readable on drop */
function transfer(data: Record<string, string>) {
  return { types: Object.keys(data), getData: (type: string) => data[type] ?? '' } as unknown as DataTransfer
}
const MIME = 'application/x-d2r-characters'
const carrying = (refs: CharacterRef[]) => transfer({ [MIME]: JSON.stringify(refs) })

/** waits for the dialog and answers it */
async function answer(value: string | null) {
  await vi.waitFor(() => expect(dialog.current).not.toBeNull())
  const d = dialog.current!
  d.resolve(value)
  await flushPromises()
  return d
}

const toasts = () => store.toasts.map((t) => [t.kind, t.text])

beforeEach(() => {
  store.status = { language: 'en' } as Status
  store.toasts.splice(0)
  store.revision = 0
  dialog.current = null
  localStorage.clear()
  vi.spyOn(api, 'status').mockResolvedValue({ language: 'en' } as Status)
})

describe('deletion of a folder that keeps saves of other modes', { tags: ['component'] }, () => {
  const deleteButton = (w: W, label: string) => li(w, label).findAll('.tools button')[1]

  it('empty in the mode shown but not in the others: deletion refused, with the reason', () => {
    const w = sidebar({ folders: [ACTIVE, folder('Autres', 0, false, true)] })
    expect(deleteButton(w, 'Autres').attributes('disabled')).toBeDefined()
    expect(deleteButton(w, 'Autres').attributes('title')).toBe('This folder holds saves of other game modes')
  })

  it('says so in French', () => {
    store.status = { language: 'fr' } as Status
    const w = sidebar({ folders: [ACTIVE, folder('Autres', 0, false, true)] })
    expect(deleteButton(w, 'Autres').attributes('title')).toBe(
      "Ce dossier contient des sauvegardes d'autres modes de jeu",
    )
  })

  it('with characters of the mode shown, the reason stays the one of a folder that is not empty', () => {
    const w = sidebar({ folders: [ACTIVE, folder('Plein', 2, false, true)] })
    expect(deleteButton(w, 'Plein').attributes('disabled')).toBeDefined()
    expect(deleteButton(w, 'Plein').attributes('title')).toBe('Only an empty folder can be deleted')
  })
})

describe('side bar of the folders', () => {
  it('lists the folders, the views of the active characters and the shared stash, with their counts', {
    tags: ['component'],
  }, () => {
    const w = sidebar()
    expect(w.get('.window-title').text()).toBe('Locations')
    expect(entries(w)).toEqual([
      ['Active characters', '7', 'active'],
      ['Played characters', '5', ''],
      ['Mules', '2', ''],
      ['Shared stash', '4', ''],
      ['Archives', '3', ''],
      ['Vide', '0', ''],
    ])
    expect(w.findAll('li').map((l) => l.classes('sub-entry'))).toEqual([false, true, true, true, false, false])
    expect(w.get('.new').text()).toBe('New folder')
    expect(w.get('.new').getComponent(ButtonIcon).props('name')).toBe('newFolder')
    expect(w.get('.hint').html()).toContain('onto <b>Active characters</b> to give them back to the game.')
  })

  it('tells the active characters from the folders: icon, folding, tools', { tags: ['component'] }, () => {
    const w = sidebar()
    const [active, , , , mules, empty] = w.findAll('li')
    expect(active.attributes('aria-expanded')).toBe('true')
    expect(active.get('.fold').attributes('title')).toBe('Collapse')
    expect(active.get('.fold').classes('folded')).toBe(false)
    expect(active.find('.tools').exists()).toBe(false)
    expect(active.get('path').attributes('d')).toMatch(/^M4 16 L15 5/)
    expect(active.findComponent(FolderIcon).exists()).toBe(false)
    expect(mules.attributes('aria-expanded')).toBeUndefined()
    expect(mules.find('.fold').exists()).toBe(false)
    expect(mules.get('path').attributes('d')).toMatch(/^M2\.5 5\.5/)
    expect(mules.getComponent(FolderIcon).classes()).toEqual(['icon'])
    const tools = (l: typeof mules) =>
      l.findAll('.tools button').map((b) => [b.text(), b.attributes('title'), b.attributes('disabled')])
    expect(tools(mules)).toEqual([
      ['✎', 'Rename', undefined],
      ['✕', 'Only an empty folder can be deleted', ''],
    ])
    expect(tools(empty)).toEqual([
      ['✎', 'Rename', undefined],
      ['✕', 'Delete', undefined],
    ])
    const sub = w.findAll('li.sub-entry')
    expect(sub[0].get('path').attributes('d')).toMatch(/^M10 3\.5/)
    expect(sub[1].get('path').attributes('d')).toMatch(/^M3\.5 7\.5/)
  })

  it('is translated into French', { tags: ['component'] }, () => {
    store.status = { language: 'fr' } as Status
    const w = sidebar({ folders: [ACTIVE, MULES] })
    expect(w.get('.window-title').text()).toBe('Emplacements')
    expect(entries(w).map(([label]) => label)).toEqual([
      'Active characters',
      'Personnages joués',
      'Mules',
      'Coffre partagé',
      'Archives',
    ])
    expect(w.get('.fold').attributes('title')).toBe('Replier')
    expect(w.findAll('.tools button').map((b) => b.attributes('title'))).toEqual([
      'Renommer',
      'Seul un dossier vide peut être supprimé',
    ])
    expect(w.get('.new').text()).toBe('Nouveau dossier')
    expect(w.get('.hint').html()).toContain('ou sur <b>Personnages actifs</b> pour les rendre au jeu.')
  })

  it('does not show the played / mules views without a mule pattern, but keeps the shared stash', {
    tags: ['component'],
  }, () => {
    const w = sidebar({ kindCounts: null })
    expect(entries(w).map(([label]) => label)).toEqual(['Active characters', 'Shared stash', 'Archives', 'Vide'])
  })

  it('scrolls inside its frame when its entries are higher than the window', { tags: ['component'] }, () => {
    const w = sidebar()
    expect(w.get('aside.sidebar').classes()).toContain('window')
    expect(w.find('aside.sidebar > .window-body > ul').exists()).toBe(true)
    expect(w.find('.window-body .window-title').exists()).toBe(false)
  })

  it('highlights the selected view', { tags: ['component'] }, () => {
    expect(entries(sidebar({ selected: PLAYED_VIEW })).map(([, , c]) => c)).toEqual(['', 'active', '', '', '', ''])
    expect(entries(sidebar({ selected: MULES_VIEW })).map(([, , c]) => c)).toEqual(['', '', 'active', '', '', ''])
    expect(entries(sidebar({ selected: STASH_VIEW })).map(([, , c]) => c)).toEqual(['', '', '', 'active', '', ''])
    expect(entries(sidebar({ selected: 'Vide' })).map(([, , c]) => c)).toEqual(['', '', '', '', '', 'active'])
  })

  it('draws a gold bar on the left edge of the selected entry, without moving its text', {
    tags: ['integration'],
  }, () => {
    // body of a rule of the component; empty when there is none
    const rule = (selector: string) => source.split(`\n${selector} {`)[1]?.split('}')[0] ?? ''
    const bar = rule('li.active:not(.drop)')
    // the 1 px border that every entry already has, then the rest of the width inside it
    expect(bar).toContain('border-left: 1px solid var(--gold);')
    expect(bar).toContain('box-shadow: inset calc(var(--selection-bar) - 1px) 0 0 var(--gold);')
    expect(bar).not.toContain('padding')
    expect(rule('li')).toContain('border: 1px dashed transparent;')
    // the drop target keeps its dashed frame alone
    expect(rule('li.drop')).toContain('border-color: var(--gold);')
    expect(rule('li.drop')).not.toContain('box-shadow')
  })

  it('chooses an entry on click', { tags: ['component'] }, async () => {
    const w = sidebar()
    await li(w, 'Played characters').trigger('click')
    await w.findAll('li.sub-entry')[1].trigger('click')
    await li(w, 'Shared stash').trigger('click')
    await li(w, 'Vide').trigger('click')
    expect(w.emitted('select')).toEqual([[PLAYED_VIEW], [MULES_VIEW], [STASH_VIEW], ['Vide']])
  })

  it('folds and unfolds the sub-entries with a click on the active characters, and remembers it', {
    tags: ['component'],
  }, async () => {
    const w = sidebar({ selected: MULES_VIEW })
    await li(w, 'Active characters').trigger('click')
    expect(w.emitted('select')).toEqual([['']])
    expect(localStorage.getItem('d2r.sidebarFolded')).toBe('1')
    expect(entries(w)).toEqual([
      ['Active characters', '7', 'active'],
      ['Archives', '3', ''],
      ['Vide', '0', ''],
    ])
    const active = w.get('li')
    expect(active.attributes('aria-expanded')).toBe('false')
    expect(active.get('.fold').classes('folded')).toBe(true)
    expect(active.get('.fold').attributes('title')).toBe('Expand')

    await active.trigger('click')
    expect(localStorage.getItem('d2r.sidebarFolded')).toBe('0')
    expect(entries(w).map(([label]) => label)).toHaveLength(6)
    expect(w.get('li').attributes('aria-expanded')).toBe('true')
  })

  it('stays folded when mounted if it was folded, without underlining the entry for a folder', {
    tags: ['component'],
  }, () => {
    localStorage.setItem('d2r.sidebarFolded', '1')
    expect(entries(sidebar({ selected: 'Vide' }))).toEqual([
      ['Active characters', '7', ''],
      ['Archives', '3', ''],
      ['Vide', '0', 'active'],
    ])
  })

  it('creates a folder and selects it', { tags: ['component'] }, async () => {
    const create = vi.spyOn(api, 'createFolder').mockResolvedValue([])
    const w = sidebar()
    await w.get('.new').trigger('click')
    expect((await answer(' Runes ')).title).toBe('New archive folder')
    expect(create).toHaveBeenCalledWith('Runes')
    expect(w.emitted('select')).toEqual([['Runes']])
  })

  it('selects nothing when the creation is cancelled', { tags: ['component'] }, async () => {
    const create = vi.spyOn(api, 'createFolder')
    const w = sidebar()
    await w.get('.new').trigger('click')
    await answer(null)
    expect(create).not.toHaveBeenCalled()
    expect(w.emitted('select')).toBeUndefined()
  })
})

describe('rename a folder', { tags: ['component'] }, () => {
  const renameButton = (w: W, label: string) => li(w, label).get('.tools button')

  it('offers the old name, renames, announces it and follows the selected folder', async () => {
    const rename = vi.spyOn(api, 'renameFolder').mockResolvedValue([])
    const w = sidebar({ selected: 'Archives' })
    await renameButton(w, 'Archives').trigger('click')
    const d = await answer(' Runes ')
    expect([d.kind, d.title, d.message, d.value, d.okLabel]).toEqual([
      'prompt',
      'Rename folder',
      '',
      'Archives',
      'Rename',
    ])
    expect(rename).toHaveBeenCalledWith('Archives', 'Runes')
    expect(toasts()).toEqual([['ok', 'Folder renamed to “Runes”']])
    expect(w.emitted('select')).toEqual([['Runes']])
    expect(store.revision).toBe(1)
  })

  it('does not change the selection when the renamed folder is not selected', async () => {
    vi.spyOn(api, 'renameFolder').mockResolvedValue([])
    const w = sidebar()
    await renameButton(w, 'Archives').trigger('click')
    await answer('Runes')
    expect(w.emitted('select')).toBeUndefined()
    expect(store.revision).toBe(1)
  })

  it('does nothing when cancelled, or when the name is empty or unchanged', async () => {
    const rename = vi.spyOn(api, 'renameFolder')
    const w = sidebar()
    for (const value of [null, '', ' Archives ']) {
      await renameButton(w, 'Archives').trigger('click')
      await answer(value)
    }
    expect(rename).not.toHaveBeenCalled()
    expect(toasts()).toEqual([])
  })

  it('shows the error of the server', async () => {
    vi.spyOn(api, 'renameFolder').mockRejectedValue(new Error('Nom déjà pris'))
    const w = sidebar({ selected: 'Archives' })
    await renameButton(w, 'Archives').trigger('click')
    await answer('Runes')
    expect(toasts()).toEqual([['error', 'Nom déjà pris']])
    expect(w.emitted('select')).toBeUndefined()
    expect(store.revision).toBe(0)
  })

  it('does not select the folder with a click on its tools', async () => {
    const w = sidebar()
    await renameButton(w, 'Archives').trigger('click')
    expect(w.emitted('select')).toBeUndefined()
  })
})

describe('delete a folder', { tags: ['component'] }, () => {
  const deleteButton = (w: W) => li(w, 'Vide').findAll('.tools button')[1]

  it('asks for a confirmation, deletes, announces it and goes back to the active characters', async () => {
    const del = vi.spyOn(api, 'deleteFolder').mockResolvedValue([])
    const w = sidebar({ selected: 'Vide' })
    await deleteButton(w).trigger('click')
    const d = await answer('')
    expect([d.kind, d.title, d.message, d.okLabel, d.danger]).toEqual([
      'confirm',
      'Delete folder',
      'Delete the empty folder “Vide”?',
      'Delete',
      true,
    ])
    expect(del).toHaveBeenCalledWith('Vide')
    expect(toasts()).toEqual([['ok', 'Folder “Vide” deleted']])
    expect(w.emitted('select')).toEqual([['']])
    expect(store.revision).toBe(1)
  })

  it('keeps the selection when the deleted folder is not selected', async () => {
    vi.spyOn(api, 'deleteFolder').mockResolvedValue([])
    const w = sidebar()
    await deleteButton(w).trigger('click')
    await answer('')
    expect(w.emitted('select')).toBeUndefined()
    expect(store.revision).toBe(1)
  })

  it('deletes nothing when cancelled', async () => {
    const del = vi.spyOn(api, 'deleteFolder')
    const w = sidebar()
    await deleteButton(w).trigger('click')
    await answer(null)
    expect(del).not.toHaveBeenCalled()
  })

  it('shows the error of the server', async () => {
    vi.spyOn(api, 'deleteFolder').mockRejectedValue(new Error('Dossier non vide'))
    const w = sidebar({ selected: 'Vide' })
    await deleteButton(w).trigger('click')
    await answer('')
    expect(toasts()).toEqual([['error', 'Dossier non vide']])
    expect(w.emitted('select')).toBeUndefined()
    expect(store.revision).toBe(0)
  })
})

describe('drag and drop of the characters', { tags: ['component'] }, () => {
  const moved = (...names: string[]) => ({ moved: names.map((name) => ({ name }) as MoveResult) })
  const REFS = [
    { folder: '', name: 'Amazone' },
    { folder: 'Vide', name: 'Barbare' },
  ]

  it('marks the hovered folder and archives the characters dropped on it', async () => {
    const move = vi.spyOn(api, 'move').mockResolvedValue(moved('Amazone'))
    const w = sidebar()
    const target = li(w, 'Vide')
    const dataTransfer = carrying(REFS)
    await target.trigger('dragenter', { dataTransfer })
    expect(target.classes('drop')).toBe(true)
    const over = new Event('dragover', { cancelable: true })
    target.element.dispatchEvent(over)
    expect(over.defaultPrevented).toBe(true)
    await target.trigger('drop', { dataTransfer })
    await flushPromises()
    expect(target.classes('drop')).toBe(false)
    expect(move).toHaveBeenCalledWith([REFS[0]], 'Vide', { createTarget: false, force: false })
    expect(toasts()).toEqual([['ok', 'Amazone archived in “Vide”']])
    expect(w.emitted('select')).toBeUndefined()
  })

  it('keeps the mark while the pointer stays in the entry (its children hovered)', async () => {
    const w = sidebar()
    const target = li(w, 'Archives')
    const dataTransfer = carrying(REFS)
    await target.trigger('dragenter', { dataTransfer })
    await target.get('.label').trigger('dragenter', { dataTransfer })
    await target.trigger('dragleave')
    expect(target.classes('drop')).toBe(true)
    await target.trigger('dragleave')
    expect(target.classes('drop')).toBe(false)
    await target.trigger('dragleave')
    await target.trigger('dragenter', { dataTransfer })
    expect(target.classes('drop')).toBe(true)
  })

  it('ignores what does not come from the list of the characters', async () => {
    const move = vi.spyOn(api, 'move')
    const w = sidebar()
    const target = li(w, 'Archives')
    await target.trigger('dragenter', { dataTransfer: transfer({ 'text/plain': 'Amazone' }) })
    expect(target.classes('drop')).toBe(false)
    await target.trigger('dragenter')
    expect(target.classes('drop')).toBe(false)
    await target.trigger('drop', { dataTransfer: transfer({ 'text/plain': 'Amazone' }) })
    await target.trigger('drop')
    await flushPromises()
    expect(move).not.toHaveBeenCalled()
  })

  it('gives back to the game the characters dropped on a view of the active characters', async () => {
    const move = vi.spyOn(api, 'move').mockResolvedValue(moved('Barbare'))
    const w = sidebar()
    const played = li(w, 'Played characters')
    await played.trigger('dragenter', { dataTransfer: carrying(REFS) })
    expect(entries(w)[1]).toEqual(['Played characters', '5', 'drop'])
    expect(entries(w)[0][2]).toBe('active')
    await played.trigger('drop', { dataTransfer: carrying(REFS) })
    await flushPromises()
    expect(entries(w)[1][2]).toBe('')
    expect(move).toHaveBeenCalledWith([REFS[1]], '', { createTarget: false, force: false })
    expect(toasts()).toEqual([['ok', 'Barbare restored to Active characters']])
  })

  it('accepts the drop on the active characters themselves', async () => {
    const move = vi.spyOn(api, 'move').mockResolvedValue(moved('Barbare'))
    const w = sidebar()
    const active = li(w, 'Active characters')
    await active.trigger('dragenter', { dataTransfer: carrying(REFS) })
    expect(active.classes('drop')).toBe(true)
    await active.trigger('drop', { dataTransfer: carrying(REFS) })
    await flushPromises()
    expect(move).toHaveBeenCalledWith([REFS[1]], '', { createTarget: false, force: false })
    expect(w.emitted('select')).toBeUndefined()
  })
})
