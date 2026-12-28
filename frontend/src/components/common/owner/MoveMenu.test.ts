/** @module-tag component */
import { flushPromises, mount } from '@vue/test-utils'
import { beforeEach, describe, expect, it, vi } from 'vitest'
import { api, type CharacterRef, type FolderInfo, type MoveResult, type Status } from '../../../api'
import { dialog } from '../../../dialogs'
import { store } from '../../../store'
import MoveMenu from './MoveMenu.vue'

const folder = (name: string, active = false) => ({ name, label: name, active, characterCount: 1, holdsOtherModes: false }) as FolderInfo
const FOLDERS = [folder('', true), folder('Mules'), folder('Runes')]

function menu(refs: CharacterRef[], label?: string) {
  return mount(MoveMenu, { props: { refs, folders: FOLDERS, label } })
}

const options = (w: ReturnType<typeof menu>) => w.findAll('option').map((o) => [o.attributes('value'), o.text()])

const moved = (...names: string[]) => ({ moved: names.map((name) => ({ name }) as MoveResult) })

/** waits for the dialog that asks for the name of the folder and answers it */
async function answer(value: string | null) {
  await vi.waitFor(() => expect(dialog.current).not.toBeNull())
  dialog.current!.resolve(value)
  await flushPromises()
}

beforeEach(() => {
  store.status = { language: 'en' } as Status
  store.toasts.splice(0)
  dialog.current = null
  vi.spyOn(api, 'status').mockResolvedValue({ language: 'en' } as Status)
})

describe('move menu', () => {
  it('offers the folders except the one that all the characters come from', () => {
    expect(options(menu([{ folder: 'Mules', name: 'A' }]))).toEqual([
      ['', 'Move to…'],
      ['__root__', '↩ Active characters (restore)'],
      ['Runes', 'Folder: Runes'],
      ['__new__', '+ New folder…'],
    ])
  })

  it('offers every folder when the characters come from several folders', () => {
    const w = menu([
      { folder: '', name: 'A' },
      { folder: 'Mules', name: 'B' },
    ])
    expect(options(w).map(([v]) => v)).toEqual(['', '__root__', 'Mules', 'Runes', '__new__'])
  })

  it('replaces the default label and is disabled without a character', () => {
    const w = menu([], 'Archiver')
    expect(w.get('option').text()).toBe('Archiver')
    expect(w.get('select').attributes('disabled')).toBeDefined()
    expect(menu([{ folder: '', name: 'A' }]).get('select').attributes('disabled')).toBeUndefined()
  })

  it('moves the characters to the chosen folder, announces it and goes back to the label', async () => {
    const move = vi.spyOn(api, 'move').mockResolvedValue(moved('A'))
    const refs = [{ folder: '', name: 'A' }]
    const w = menu(refs)
    await w.get('select').setValue('Runes')
    expect((w.get('select').element as HTMLSelectElement).value).toBe('')
    await flushPromises()
    expect(move).toHaveBeenCalledWith(refs, 'Runes', { createTarget: false, force: false })
    expect(w.emitted('moved')).toHaveLength(1)
  })

  it('restores to the active characters', async () => {
    const move = vi.spyOn(api, 'move').mockResolvedValue(moved('A'))
    const w = menu([{ folder: 'Mules', name: 'A' }])
    await w.get('select').setValue('__root__')
    await flushPromises()
    expect(move.mock.calls[0][1]).toBe('')
    expect(w.emitted('moved')).toHaveLength(1)
  })

  it('announces nothing when the move fails', async () => {
    vi.spyOn(api, 'move').mockRejectedValue(new Error('Disque plein'))
    const w = menu([{ folder: '', name: 'A' }])
    await w.get('select').setValue('Mules')
    await flushPromises()
    expect(w.emitted('moved')).toBeUndefined()
  })

  it('creates a new folder then moves the characters to it', async () => {
    const create = vi.spyOn(api, 'createFolder').mockResolvedValue([])
    const move = vi.spyOn(api, 'move').mockResolvedValue(moved('A'))
    const w = menu([{ folder: '', name: 'A' }])
    await w.get('select').setValue('__new__')
    await answer('Neuf')
    expect(create).toHaveBeenCalledWith('Neuf')
    expect(move.mock.calls[0][1]).toBe('Neuf')
    expect(w.emitted('moved')).toHaveLength(1)
  })

  it('moves nothing when the creation of the folder is cancelled', async () => {
    const move = vi.spyOn(api, 'move')
    const w = menu([{ folder: '', name: 'A' }])
    await w.get('select').setValue('__new__')
    await answer(null)
    expect(move).not.toHaveBeenCalled()
    expect(w.emitted('moved')).toBeUndefined()
  })

  it('ignores the return to the label of the menu', async () => {
    const move = vi.spyOn(api, 'move')
    const w = menu([{ folder: 'Mules', name: 'A' }])
    await w.get('select').setValue('')
    await flushPromises()
    expect(move).not.toHaveBeenCalled()
  })

  it('does not pass a click on the menu on to the row that holds it', async () => {
    const row = mount({
      components: { MoveMenu },
      data: () => ({ clicks: 0, refs: [{ folder: '', name: 'A' }], folders: FOLDERS }),
      template: '<div @click="clicks++"><MoveMenu :refs="refs" :folders="folders" /></div>',
    })
    await row.get('select').trigger('click')
    expect(row.vm.clicks).toBe(0)
  })
})
