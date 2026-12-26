import { describe, expect, it } from 'vitest'
import html from '../overlay.html?raw'
import manifest from '../package.json?raw'
import application from '../vite.config'
import overlay from '../vite.overlay.config'
import css from './style.css?raw'

const page = new DOMParser().parseFromString(html, 'text/html')

describe('page of the overlay', () => {
  // built together, the two pages would share the chunk of style.css: the application would then read it before the
  // styles of its components, and no longer after them
  it('is built apart, after the application, into the same folder', () => {
    const { build } = JSON.parse(manifest).scripts
    expect(build).toMatch(/ && vite build && vite build --config vite\.overlay\.config\.ts$/)
    expect(application.build?.rolldownOptions).toBeUndefined()
    expect(overlay.build).toMatchObject({
      ...application.build,
      emptyOutDir: false,
      rolldownOptions: { input: 'overlay.html' },
    })
  })

  it('loads its own entry, not the application', () => {
    const scripts = [...page.querySelectorAll('script')].map((script) => script.getAttribute('src'))
    expect(scripts).toEqual(['/src/overlay.ts'])
    expect(page.querySelector('#app')).not.toBeNull()
  })

  it('has no background: the game shows through its window', () => {
    expect(page.documentElement.className).toBe('overlay')
    expect(css).toMatch(/\n:root\.overlay,\n\.overlay > body \{\s*background: transparent;\s*\}/)
  })

  // a bar takes some of the window, which has the exact size of its surface: the other bar then shows too, and both stay
  it('has no scroll bar around its surface', () => {
    expect(css).toMatch(/\n:root\.overlay \{\s*scrollbar-width: none;\s*\}/)
  })
})
