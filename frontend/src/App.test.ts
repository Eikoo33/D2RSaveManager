import { mount } from '@vue/test-utils'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { api, ApiError } from './api'
import App from './App.vue'
// même résolution que le src du template : '/favicon.svg' au build, son contenu en ligne sous Vitest
import favicon from '/favicon.svg'

describe('App', () => {
  beforeEach(() => {
    vi.useFakeTimers()
    vi.spyOn(api, 'status').mockRejectedValue(new ApiError(0, 'OFFLINE', 'hors ligne'))
  })
  afterEach(() => {
    vi.restoreAllMocks()
    vi.useRealTimers()
  })

  it("affiche dans l'en-tête l'icône de l'application, la même que celle de l'onglet", () => {
    const w = mount(App, { shallow: true })
    const logo = w.find('.brand img.logo')
    expect(logo.attributes('src')).toBe(favicon)
    expect(w.find('.brand svg').exists()).toBe(false)
    w.unmount()
  })
})
