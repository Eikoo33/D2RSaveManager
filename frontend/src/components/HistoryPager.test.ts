import { mount } from '@vue/test-utils'
import { beforeEach, describe, expect, it } from 'vitest'
import type { Status } from '../api'
import { store } from '../store'
import HistoryPager from './HistoryPager.vue'

function pager(total: number, page: number, size = 20) {
  return mount(HistoryPager, { props: { total, page, size } })
}

/** bouton désigné par son infobulle */
const button = (w: ReturnType<typeof pager>, title: string) => w.get(`button[title="${title}"]`)

const disabled = (w: ReturnType<typeof pager>) =>
  w.findAll('button').map((b) => [b.attributes('title'), b.attributes('disabled') !== undefined])

beforeEach(() => {
  store.status = { language: 'en' } as Status
})

describe("pagination d'un historique", () => {
  it('affiche les lignes montrées, le total et la page', () => {
    const w = pager(1234, 1, 50)
    expect(w.get('.faint').text()).toBe('51–100 of 1,234')
    expect(w.get('.pos').text()).toBe('page 2 / 25')
  })

  it("s'arrête au total sur la dernière page", () => {
    const w = pager(45, 2)
    expect(w.get('.faint').text()).toBe('41–45 of 45')
    expect(w.get('.pos').text()).toBe('page 3 / 3')
  })

  it('montre une page vide sans ligne', () => {
    const w = pager(0, 0)
    expect(w.get('.faint').text()).toBe('0–0 of 0')
    expect(w.get('.pos').text()).toBe('page 1 / 1')
    expect(disabled(w).every(([, off]) => off)).toBe(true)
  })

  it("s'affiche dans la langue de l'interface", () => {
    store.status = { language: 'fr' } as Status
    const w = pager(1234, 0)
    expect(w.get('.faint').text()).toBe('1–20 sur 1 234')
    expect(w.get('.size').text()).toContain('par page')
  })

  it('désactive les boutons qui sortiraient des pages', () => {
    expect(disabled(pager(100, 0))).toEqual([
      ['First page', true],
      ['Previous page', true],
      ['Next page', false],
      ['Last page', false],
    ])
    expect(disabled(pager(100, 4))).toEqual([
      ['First page', false],
      ['Previous page', false],
      ['Next page', true],
      ['Last page', true],
    ])
  })

  it('demande la première, la précédente, la suivante ou la dernière page', async () => {
    const w = pager(100, 2)
    await button(w, 'First page').trigger('click')
    await button(w, 'Previous page').trigger('click')
    await button(w, 'Next page').trigger('click')
    await button(w, 'Last page').trigger('click')
    expect(w.emitted('update:page')).toEqual([[0], [1], [3], [4]])
  })

  it("ramène à la dernière page existante quand l'historique a rétréci", async () => {
    const w = pager(30, 5)
    await button(w, 'Previous page').trigger('click')
    expect(w.emitted('update:page')).toEqual([[1]])
  })

  it('propose 20, 50 ou 100 lignes par page et demande la taille choisie', async () => {
    const w = pager(100, 0, 50)
    expect(w.findAll('option').map((o) => o.text())).toEqual(['20', '50', '100'])
    expect((w.get('select').element as HTMLSelectElement).value).toBe('50')
    await w.get('select').setValue('100')
    expect(w.emitted('update:size')).toEqual([[100]])
  })
})
