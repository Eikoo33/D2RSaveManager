import { enableAutoUnmount, mount } from '@vue/test-utils'
import { afterEach, beforeEach, describe, expect, it } from 'vitest'
import { scanStatus } from '../scans.fixture'
import { store } from '../store'
import ScanState from './ScanState.vue'

enableAutoUnmount(afterEach)

beforeEach(() => {
  store.status = scanStatus()
})

const lines = () =>
  mount(ScanState)
    .findAll('.state-line')
    .map((s) => s.text())

describe('state of the scan', () => {
  it('gives the last scan and the next automatic one, after what a scan does', () => {
    expect(mount(ScanState).get('.intro').text()).toBe(
      'A scan reads the saves and keeps them in memory; its summary is recorded in the scan history. '
        + 'Only the date and size of the files are read as long as nothing changes.',
    )
    expect(lines()).toEqual(['Last scan: 12/07/2026, 03:04 PM', 'next automatic scan: 12/07/2026, 03:14 PM'])
  })

  it('is translated into French, the automatic scan being disabled', () => {
    store.status = scanStatus({ language: 'fr', nextScanAt: 0 })
    expect(mount(ScanState).get('.intro').text()).toBe(
      'Un scan lit les sauvegardes et les garde en mémoire ; son résumé est enregistré dans l\'historique des scans. '
        + 'Tant que rien ne change, seules la date et la taille des fichiers sont lues.',
    )
    expect(lines()).toEqual(['Dernier scan : 07/12/2026 15:04', 'scan automatique désactivé'])
  })

  it('tells the continuous scan while the game is running', () => {
    store.status = scanStatus({ liveScan: true })
    expect(lines()).toEqual([
      'Last scan: 12/07/2026, 03:04 PM',
      'continuous scan: the game is running, saved files are picked up immediately',
    ])
  })

  it('shows no state until the status is known', () => {
    store.status = null
    expect(lines()).toEqual([])
  })
})
