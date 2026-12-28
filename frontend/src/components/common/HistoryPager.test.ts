import { mount } from '@vue/test-utils'
import { beforeEach, describe, expect, it } from 'vitest'
import type { Status } from '../../api'
import { store } from '../../store'
import HistoryPager from './HistoryPager.vue'
import source from './HistoryPager.vue?raw'

function pager(total: number, page: number, size = 20) {
  return mount(HistoryPager, { props: { total, page, size } })
}

/** button named by its tooltip */
const button = (w: ReturnType<typeof pager>, title: string) => w.get(`button[title="${title}"]`)

const disabled = (w: ReturnType<typeof pager>) =>
  w.findAll('button').map((b) => [b.attributes('title'), b.attributes('disabled') !== undefined])

beforeEach(() => {
  store.status = { language: 'en' } as Status
})

describe('pager of a history', () => {
  it('shows the rows shown, the total and the page', { tags: ['component'] }, () => {
    const w = pager(1234, 1, 50)
    expect(w.get('.faint').text()).toBe('51–100 of 1,234')
    expect(w.get('.pos').text()).toBe('page 2 / 25')
  })

  it('stops at the total on the last page', { tags: ['component'] }, () => {
    const w = pager(45, 2)
    expect(w.get('.faint').text()).toBe('41–45 of 45')
    expect(w.get('.pos').text()).toBe('page 3 / 3')
  })

  it('shows an empty page without rows', { tags: ['component'] }, () => {
    const w = pager(0, 0)
    expect(w.get('.faint').text()).toBe('0–0 of 0')
    expect(w.get('.pos').text()).toBe('page 1 / 1')
    expect(disabled(w).every(([, off]) => off)).toBe(true)
  })

  it('is written in the language of the interface', { tags: ['component'] }, () => {
    store.status = { language: 'fr' } as Status
    const w = pager(1234, 0)
    expect(w.get('.faint').text()).toBe('1–20 sur 1 234')
    expect(w.get('.size').text()).toContain('par page')
  })

  it('disables the buttons that would leave the pages', { tags: ['component'] }, () => {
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

  it('asks for the first, the previous, the next or the last page', { tags: ['component'] }, async () => {
    const w = pager(100, 2)
    await button(w, 'First page').trigger('click')
    await button(w, 'Previous page').trigger('click')
    await button(w, 'Next page').trigger('click')
    await button(w, 'Last page').trigger('click')
    expect(w.emitted('update:page')).toEqual([[0], [1], [3], [4]])
  })

  it('goes back to the last page that exists when the history has shrunk', { tags: ['component'] }, async () => {
    const w = pager(30, 5)
    await button(w, 'Previous page').trigger('click')
    expect(w.emitted('update:page')).toEqual([[1]])
  })

  it('offers 20, 50 or 100 rows per page and asks for the size chosen', { tags: ['component'] }, async () => {
    const w = pager(100, 0, 50)
    expect(w.findAll('option').map((o) => o.text())).toEqual(['20', '50', '100'])
    expect((w.get('select').element as HTMLSelectElement).value).toBe('50')
    await w.get('select').setValue('100')
    expect(w.emitted('update:size')).toEqual([[100]])
  })
  it('is the foot of its window, with the shared look of a foot', { tags: ['integration'] }, () => {
    expect(pager(45, 0).classes()).toContain('window-foot')
    // a rule of its own would win over the shared one
    expect(source).not.toContain('\n.pager {')
  })
})
