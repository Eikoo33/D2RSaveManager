/** @module-tag integration */
import { describe, expect, it } from 'vitest'
import css from './style.css?raw'

/**
 * The page grows with the screen: `--z` enlarges the whole application, step by step. happy-dom applies neither the
 * media queries nor the zoom: the rules are read as text.
 */

const withoutComments = (text: string) => text.replace(/\/\*[\s\S]*?\*\//g, '')
const sheet = withoutComments(css)

// App, every component and the style sheets that some of them share, read as text
const components = import.meta.glob<string>(['./**/*.vue', './components/**/*.css'], {
  eager: true,
  query: '?raw',
  import: 'default',
})

describe('files read by these tests', () => {
  it('are App, every component and every shared style sheet, whatever their folder', () => {
    const all = Object.keys(import.meta.glob(['./**/*.{vue,css}', '!./*.css']))
    expect(Object.keys(components).sort()).toEqual(all.sort())
  })
})

describe('page that grows with the screen', () => {
  it('enlarges the page by steps, on the width and the height of the window', () => {
    const steps = [
      ...sheet.matchAll(
        /@media \(min-width: (\d+)px\) and \(min-height: (\d+)px\) \{\s*:root \{\s*--z: ([\d.]+);\s*\}\s*\}/g,
      ),
    ].map((step) => step.slice(1).map(Number))
    expect(steps).toEqual([
      [1800, 900, 1.15],
      [2200, 1100, 1.3],
      [2500, 1250, 1.45],
    ])
  })

  it('keeps the page at its size under the first step', () => {
    expect(sheet.match(/--z: [^;]+;/g)?.[0]).toBe('--z: 1;')
    expect(sheet.match(/--z: /g)).toHaveLength(4)
  })

  it('never enlarges the page more than 1.45 times, even on a 4K screen', () => {
    const zooms = [...sheet.matchAll(/--z:\s*([^;}]+)/g)].map((zoom) => Number(zoom[1]))
    expect(Math.max(...zooms)).toBe(1.45)
  })

  it('zooms the root of the application, dialogs and notifications included, once; only the frame cancels it', () => {
    expect(sheet).toMatch(/\n#app \{\s*zoom: var\(--z\);\s*\}/)
    const all = [sheet, ...Object.values(components).map(withoutComments)].join('\n')
    expect(all.match(/\bzoom: [^;]+;/g)).toEqual(['zoom: var(--z);', 'zoom: calc(1 / var(--z));'])
  })

  it('gives the size of the window in the unit of the enlarged page', () => {
    expect(sheet).toContain('--screen-width: calc(100vw / var(--z));')
    expect(sheet).toContain('--screen-height: calc(100vh / var(--z));')
  })

  it('gives the application the height of the window', () => {
    expect(components['./App.vue']).toMatch(/\n\.app \{\n {2}height: var\(--screen-height\);/)
  })

  it.each(Object.keys(components))('never measures the window in vh or vw in %s: they ignore the zoom', (path) => {
    expect(withoutComments(components[path]).match(/.*\d[dls]?v(?:h|w|min|max)\b.*/g)).toBeNull()
  })
})
