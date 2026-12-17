import { mount } from '@vue/test-utils'
import { beforeEach, describe, expect, it, vi } from 'vitest'
import { defineComponent, h } from 'vue'
import type { Status } from '../api'
import { store } from '../store'
import FavouriteButtons from './FavouriteButtons.vue'

beforeEach(() => {
  store.status = { language: 'en' } as Status
})

describe('★ des favoris sur la ligne d’un objet', () => {
  it('est une étoile vide sans liste, dont la bulle le dit', () => {
    const b = mount(FavouriteButtons, { props: { inLists: [], lists: ['Runes'] } }).get('button.star')
    expect(b.classes()).toContain('ghost')
    expect(b.classes()).not.toContain('on')
    expect(b.text()).toBe('☆')
    expect(b.attributes('title')).toBe('In no favourite list')
    expect(b.attributes('aria-label')).toBe('In no favourite list')
  })

  it('est une étoile pleine dorée quand l’objet est dans des listes, dont la bulle les nomme', () => {
    const props = { inLists: ['Hammerdin', 'Runes'], lists: ['Hammerdin', 'Runes', 'Sorc'] }
    const b = mount(FavouriteButtons, { props }).get('button.star')
    expect(b.classes()).toContain('on')
    expect(b.text()).toBe('★')
    expect(b.attributes('title')).toBe('In: Hammerdin, Runes')
  })

  it('en français', () => {
    store.status = { language: 'fr' } as Status
    expect(mount(FavouriteButtons, { props: { inLists: [], lists: [] } }).get('button.star').attributes('title')).toBe(
      'Dans aucune liste de favoris',
    )
    const props = { inLists: ['Hammerdin', 'Runes'], lists: ['Hammerdin', 'Runes'] }
    expect(mount(FavouriteButtons, { props }).get('button.star').attributes('title')).toBe('Dans : Hammerdin, Runes')
  })

  it('émet open au clic, sans cliquer la ligne', async () => {
    const parentClick = vi.fn()
    const opened = vi.fn()
    const props = { inLists: ['Runes'], lists: ['Runes'], onOpen: opened }
    const row = defineComponent({ setup: () => () => h('div', { onClick: parentClick }, [h(FavouriteButtons, props)]) })
    const w = mount(row)
    await w.get('button.star').trigger('click')
    expect(opened).toHaveBeenCalledOnce()
    expect(parentClick).not.toHaveBeenCalled()
  })
})

const mountMenu = (inLists: string[] = ['Runes'], lists: string[] = ['Hammerdin', 'Runes']) =>
  mount(FavouriteButtons, { props: { inLists, lists }, attachTo: document.body })

describe('+ des favoris : menu des listes', () => {
  it('est un bouton icône qui annonce un menu fermé', () => {
    const b = mountMenu().get('button.add')
    expect(b.classes()).toContain('ghost')
    expect(b.text()).toBe('+')
    expect(b.attributes('title')).toBe('Add to a favourite list')
    expect(b.attributes('aria-label')).toBe('Add to a favourite list')
    expect(b.attributes('aria-haspopup')).toBe('menu')
    expect(b.attributes('aria-expanded')).toBe('false')
  })

  it('en français', () => {
    store.status = { language: 'fr' } as Status
    const w = mountMenu()
    expect(w.get('button.add').attributes('title')).toBe('Ajouter à une liste de favoris')
  })

  it('ouvre le menu des listes, cochées quand l’objet y est, le premier élément pris par le clavier', async () => {
    const parentClick = vi.fn()
    const props = { inLists: ['Runes'], lists: ['Hammerdin', 'Runes'] }
    const row = defineComponent({ setup: () => () => h('div', { onClick: parentClick }, [h(FavouriteButtons, props)]) })
    const w = mount(row, { attachTo: document.body })
    await w.get('button.add').trigger('click')
    expect(parentClick).not.toHaveBeenCalled()
    expect(w.get('button.add').attributes('aria-expanded')).toBe('true')
    const rows = w.findAll('[role="menu"] label')
    expect(rows.map((r) => r.text())).toEqual(['Hammerdin', 'Runes'])
    expect(rows.map((r) => (r.get('input').element as HTMLInputElement).checked)).toEqual([false, true])
    expect(w.get('[role="menu"] button.new').text()).toBe('New list…')
    expect(document.activeElement).toBe(rows[0]!.get('input').element)
    w.unmount()
  })

  it('cocher ou décocher une liste émet toggle et ferme le menu', async () => {
    const w = mountMenu()
    await w.get('button.add').trigger('click')
    await w.findAll('[role="menu"] input[type="checkbox"]')[0]!.setValue(true)
    expect(w.emitted('toggle')).toEqual([['Hammerdin', true]])
    expect(w.find('[role="menu"]').exists()).toBe(false)
    await w.get('button.add').trigger('click')
    await w.findAll('[role="menu"] input[type="checkbox"]')[1]!.setValue(false)
    expect(w.emitted('toggle')![1]).toEqual(['Runes', false])
    w.unmount()
  })

  it('se ferme par Échap (le clavier revient au bouton), un clic ailleurs ou un second clic sur +', async () => {
    const w = mountMenu()
    await w.get('button.add').trigger('click')
    await w.get('[role="menu"]').trigger('keydown', { key: 'Escape' })
    expect(w.find('[role="menu"]').exists()).toBe(false)
    expect(document.activeElement).toBe(w.get('button.add').element)
    await w.get('button.add').trigger('click')
    document.body.dispatchEvent(new MouseEvent('mousedown', { bubbles: true }))
    await w.vm.$nextTick()
    expect(w.find('[role="menu"]').exists()).toBe(false)
    await w.get('button.add').trigger('click')
    await w.get('[role="menu"]').trigger('mousedown')
    expect(w.find('[role="menu"]').exists()).toBe(true)
    await w.get('button.add').trigger('click')
    expect(w.find('[role="menu"]').exists()).toBe(false)
    w.unmount()
  })

  it('sans liste, ne propose que « Nouvelle liste… »', async () => {
    store.status = { language: 'fr' } as Status
    const w = mountMenu([], [])
    await w.get('button.add').trigger('click')
    expect(w.findAll('[role="menu"] input[type="checkbox"]')).toHaveLength(0)
    expect(w.get('[role="menu"] button.new').text()).toBe('Nouvelle liste…')
    w.unmount()
  })

  it('« New list… » montre un champ et Create, qui émet create avec le nom rogné et ferme le menu', async () => {
    const w = mountMenu()
    await w.get('button.add').trigger('click')
    await w.get('button.new').trigger('click')
    expect(w.find('button.new').exists()).toBe(false)
    const input = w.get('[role="menu"] input[type="text"]')
    expect(document.activeElement).toBe(input.element)
    const create = w.get('[role="menu"] button.create')
    expect(create.text()).toBe('Create')
    expect(create.classes()).not.toContain('ghost')
    expect(create.attributes('disabled')).toBeDefined()
    await input.setValue('   ')
    expect(create.attributes('disabled')).toBeDefined()
    await w.get('[role="menu"] form').trigger('submit')
    expect(w.emitted('create')).toBeUndefined()
    await input.setValue('  Sorc gear ')
    expect(create.attributes('disabled')).toBeUndefined()
    await w.get('[role="menu"] form').trigger('submit')
    expect(w.emitted('create')).toEqual([['Sorc gear']])
    expect(w.find('[role="menu"]').exists()).toBe(false)
    await w.get('button.add').trigger('click')
    expect(w.find('button.new').exists()).toBe(true)
    w.unmount()
  })
})

describe('objet qui ne peut pas être un favori (compact ou caché)', () => {
  it('garde ses deux boutons, désactivés, dont la bulle le dit', async () => {
    const w = mount(FavouriteButtons, { props: { inLists: [], lists: ['Runes'], disabled: true } })
    for (const b of [w.get('button.star'), w.get('button.add')]) {
      expect(b.attributes('disabled')).toBeDefined()
      expect(b.attributes('title')).toBe('Cannot be a favourite')
      expect(b.attributes('aria-label')).toBe('Cannot be a favourite')
    }
    await w.get('button.add').trigger('click')
    expect(w.find('[role="menu"]').exists()).toBe(false)
    expect(w.emitted('open')).toBeUndefined()
  })

  it('en français', () => {
    store.status = { language: 'fr' } as Status
    const w = mount(FavouriteButtons, { props: { inLists: [], lists: [], disabled: true } })
    expect(w.get('button.star').attributes('title')).toBe('Ne peut pas être un favori')
    expect(w.get('button.add').attributes('title')).toBe('Ne peut pas être un favori')
  })
})
