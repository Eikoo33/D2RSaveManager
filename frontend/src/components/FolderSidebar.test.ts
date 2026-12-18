import { flushPromises, mount } from '@vue/test-utils'
import { beforeEach, describe, expect, it, vi } from 'vitest'
import { api, type CharacterRef, type FolderInfo, type MoveResult, type Status } from '../api'
import { dialog } from '../dialogs'
import { store } from '../store'
import FolderIcon from './FolderIcon.vue'
import FolderSidebar, { MULES_VIEW, PLAYED_VIEW, STASH_VIEW } from './FolderSidebar.vue'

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

/** chaque entrée : libellé, compteur, classes d'état */
const entries = (w: W) =>
  w.findAll('li').map((li) => [
    li.get('.label').text(),
    li.get('.count').text(),
    ['active', 'drop'].filter((c) => li.classes(c)).join(' '),
  ])
const li = (w: W, label: string) => w.findAll('li').find((l) => l.get('.label').text() === label)!

/** DataTransfer factice : types annoncés et données lisibles au dépôt */
function transfer(data: Record<string, string>) {
  return { types: Object.keys(data), getData: (type: string) => data[type] ?? '' } as unknown as DataTransfer
}
const MIME = 'application/x-d2r-characters'
const carrying = (refs: CharacterRef[]) => transfer({ [MIME]: JSON.stringify(refs) })

/** attend la boîte de dialogue et y répond */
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

describe('suppression d’un dossier qui garde des sauvegardes d’autres modes', () => {
  const deleteButton = (w: W, label: string) => li(w, label).findAll('.tools button')[1]

  it('vide dans le mode affiché mais pas dans les autres : suppression refusée, avec la raison', () => {
    const w = sidebar({ folders: [ACTIVE, folder('Autres', 0, false, true)] })
    expect(deleteButton(w, 'Autres').attributes('disabled')).toBeDefined()
    expect(deleteButton(w, 'Autres').attributes('title')).toBe('This folder holds saves of other game modes')
  })

  it('le dit en français', () => {
    store.status = { language: 'fr' } as Status
    const w = sidebar({ folders: [ACTIVE, folder('Autres', 0, false, true)] })
    expect(deleteButton(w, 'Autres').attributes('title')).toBe(
      "Ce dossier contient des sauvegardes d'autres modes de jeu",
    )
  })

  it('avec des personnages du mode affiché, la raison reste celle du dossier non vide', () => {
    const w = sidebar({ folders: [ACTIVE, folder('Plein', 2, false, true)] })
    expect(deleteButton(w, 'Plein').attributes('disabled')).toBeDefined()
    expect(deleteButton(w, 'Plein').attributes('title')).toBe('Only an empty folder can be deleted')
  })
})

describe('barre latérale des dossiers', () => {
  it('liste les dossiers, les vues des personnages actifs et le coffre partagé, avec leurs compteurs', () => {
    const w = sidebar()
    expect(w.get('.section-title').text()).toBe('Locations')
    expect(entries(w)).toEqual([
      ['Active characters', '7', 'active'],
      ['Played characters', '5', ''],
      ['Mules', '2', ''],
      ['Shared stash', '4', ''],
      ['Archives', '3', ''],
      ['Vide', '0', ''],
    ])
    expect(w.findAll('li').map((l) => l.classes('sub-entry'))).toEqual([false, true, true, true, false, false])
    expect(w.get('.new').text()).toBe('+ New folder')
    expect(w.get('.hint').html()).toContain('onto <b>Active characters</b> to give them back to the game.')
  })

  it("distingue les personnages actifs des dossiers : icône, repli, outils", () => {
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

  it('est traduite en français', () => {
    store.status = { language: 'fr' } as Status
    const w = sidebar({ folders: [ACTIVE, MULES] })
    expect(w.get('.section-title').text()).toBe('Emplacements')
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
    expect(w.get('.new').text()).toBe('+ Nouveau dossier')
    expect(w.get('.hint').html()).toContain('ou sur <b>Personnages actifs</b> pour les rendre au jeu.')
  })

  it("n'affiche pas les vues joués / mules sans motif de mules, mais garde le coffre partagé", () => {
    const w = sidebar({ kindCounts: null })
    expect(entries(w).map(([label]) => label)).toEqual(['Active characters', 'Shared stash', 'Archives', 'Vide'])
  })

  it("n'a pas d'entrée du coffre partagé en Classique, qui n'en a pas", () => {
    store.status = { language: 'en', gameMode: { gameKind: 'classic', hardcore: true } } as Status
    const w = sidebar()
    expect(entries(w).map(([label]) => label)).toEqual(['Active characters', 'Played characters', 'Mules', 'Archives', 'Vide'])
  })

  it('défile quand ses entrées dépassent la hauteur de la fenêtre', () => {
    expect(sidebar().get('aside.sidebar').classes()).toContain('scroll')
  })

  it('met en évidence la vue sélectionnée', () => {
    expect(entries(sidebar({ selected: PLAYED_VIEW })).map(([, , c]) => c)).toEqual(['', 'active', '', '', '', ''])
    expect(entries(sidebar({ selected: MULES_VIEW })).map(([, , c]) => c)).toEqual(['', '', 'active', '', '', ''])
    expect(entries(sidebar({ selected: STASH_VIEW })).map(([, , c]) => c)).toEqual(['', '', '', 'active', '', ''])
    expect(entries(sidebar({ selected: 'Vide' })).map(([, , c]) => c)).toEqual(['', '', '', '', '', 'active'])
  })

  it('choisit une entrée au clic', async () => {
    const w = sidebar()
    await li(w, 'Played characters').trigger('click')
    await w.findAll('li.sub-entry')[1].trigger('click')
    await li(w, 'Shared stash').trigger('click')
    await li(w, 'Vide').trigger('click')
    expect(w.emitted('select')).toEqual([[PLAYED_VIEW], [MULES_VIEW], [STASH_VIEW], ['Vide']])
  })

  it("replie et déplie les sous-entrées d'un clic sur les personnages actifs, et s'en souvient", async () => {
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

  it('reste replié au montage si on l’avait replié, sans souligner l’entrée pour un dossier', () => {
    localStorage.setItem('d2r.sidebarFolded', '1')
    expect(entries(sidebar({ selected: 'Vide' }))).toEqual([
      ['Active characters', '7', ''],
      ['Archives', '3', ''],
      ['Vide', '0', 'active'],
    ])
  })

  it('crée un dossier et le sélectionne', async () => {
    const create = vi.spyOn(api, 'createFolder').mockResolvedValue([])
    const w = sidebar()
    await w.get('.new').trigger('click')
    expect((await answer(' Runes ')).title).toBe('New archive folder')
    expect(create).toHaveBeenCalledWith('Runes')
    expect(w.emitted('select')).toEqual([['Runes']])
  })

  it('ne sélectionne rien si la création est annulée', async () => {
    const create = vi.spyOn(api, 'createFolder')
    const w = sidebar()
    await w.get('.new').trigger('click')
    await answer(null)
    expect(create).not.toHaveBeenCalled()
    expect(w.emitted('select')).toBeUndefined()
  })
})

describe('renommer un dossier', () => {
  const renameButton = (w: W, label: string) => li(w, label).get('.tools button')

  it("propose l'ancien nom, renomme, l'annonce et suit le dossier sélectionné", async () => {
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

  it("ne change pas la sélection quand le dossier renommé n'est pas sélectionné", async () => {
    vi.spyOn(api, 'renameFolder').mockResolvedValue([])
    const w = sidebar()
    await renameButton(w, 'Archives').trigger('click')
    await answer('Runes')
    expect(w.emitted('select')).toBeUndefined()
    expect(store.revision).toBe(1)
  })

  it("ne fait rien si on annule, si le nom est vide ou inchangé", async () => {
    const rename = vi.spyOn(api, 'renameFolder')
    const w = sidebar()
    for (const value of [null, '', ' Archives ']) {
      await renameButton(w, 'Archives').trigger('click')
      await answer(value)
    }
    expect(rename).not.toHaveBeenCalled()
    expect(toasts()).toEqual([])
  })

  it("affiche l'erreur du serveur", async () => {
    vi.spyOn(api, 'renameFolder').mockRejectedValue(new Error('Nom déjà pris'))
    const w = sidebar({ selected: 'Archives' })
    await renameButton(w, 'Archives').trigger('click')
    await answer('Runes')
    expect(toasts()).toEqual([['error', 'Nom déjà pris']])
    expect(w.emitted('select')).toBeUndefined()
    expect(store.revision).toBe(0)
  })

  it('ne sélectionne pas le dossier en cliquant sur ses outils', async () => {
    const w = sidebar()
    await renameButton(w, 'Archives').trigger('click')
    expect(w.emitted('select')).toBeUndefined()
  })
})

describe('supprimer un dossier', () => {
  const deleteButton = (w: W) => li(w, 'Vide').findAll('.tools button')[1]

  it('demande confirmation, supprime, l’annonce et revient aux personnages actifs', async () => {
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

  it("garde la sélection quand le dossier supprimé n'est pas sélectionné", async () => {
    vi.spyOn(api, 'deleteFolder').mockResolvedValue([])
    const w = sidebar()
    await deleteButton(w).trigger('click')
    await answer('')
    expect(w.emitted('select')).toBeUndefined()
    expect(store.revision).toBe(1)
  })

  it('ne supprime rien si on annule', async () => {
    const del = vi.spyOn(api, 'deleteFolder')
    const w = sidebar()
    await deleteButton(w).trigger('click')
    await answer(null)
    expect(del).not.toHaveBeenCalled()
  })

  it("affiche l'erreur du serveur", async () => {
    vi.spyOn(api, 'deleteFolder').mockRejectedValue(new Error('Dossier non vide'))
    const w = sidebar({ selected: 'Vide' })
    await deleteButton(w).trigger('click')
    await answer('')
    expect(toasts()).toEqual([['error', 'Dossier non vide']])
    expect(w.emitted('select')).toBeUndefined()
    expect(store.revision).toBe(0)
  })
})

describe('glisser-déposer des personnages', () => {
  const moved = (...names: string[]) => ({ moved: names.map((name) => ({ name }) as MoveResult) })
  const REFS = [
    { folder: '', name: 'Amazone' },
    { folder: 'Vide', name: 'Barbare' },
  ]

  it('signale le dossier survolé et y archive les personnages déposés', async () => {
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

  it("garde l'indication tant que le pointeur reste dans l'entrée (survol de ses enfants)", async () => {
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

  it('ignore ce qui ne vient pas de la liste des personnages', async () => {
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

  it('rend au jeu les personnages déposés sur une vue des personnages actifs', async () => {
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

  it('accepte le dépôt sur les personnages actifs eux-mêmes', async () => {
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
