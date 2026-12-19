import { describe, expect, it } from 'vitest'
import { CHART_HEIGHT, CHART_WIDTH, chartPoints, stepArea, stepLine } from './collectionChart'

describe('chartPoints', () => {
  it('place les jours sur une vraie échelle de temps, de 0 à la largeur', () => {
    const points = chartPoints(
      [
        { date: '2026-12-01', found: 10 },
        { date: '2026-12-04', found: 40 },
        { date: '2026-12-31', found: 60 },
      ],
      100,
    )
    expect(points).toEqual([
      { x: 0, y: 90 },
      { x: 30, y: 60 },
      { x: CHART_WIDTH, y: 40 },
    ])
  })

  it('met la hauteur à la part du total, arrondie au centième', () => {
    const points = chartPoints(
      [
        { date: '2026-03-01', found: 1 },
        { date: '2026-03-31', found: 3 },
      ],
      3,
    )
    expect(points).toEqual([
      { x: 0, y: 66.67 },
      { x: CHART_WIDTH, y: 0 },
    ])
  })

  it('compte en jours du calendrier, même au changement d’heure', () => {
    const points = chartPoints(
      [
        { date: '2026-03-28', found: 0 },
        { date: '2026-03-29', found: 0 },
        { date: '2026-03-31', found: 0 },
      ],
      1,
    )
    expect(points.map((p) => p.x)).toEqual([0, 100, CHART_WIDTH])
  })

  it('un seul jour : le point au milieu', () => {
    expect(chartPoints([{ date: '2026-12-01', found: 5 }], 10)).toEqual([{ x: CHART_WIDTH / 2, y: CHART_HEIGHT / 2 }])
  })
})

describe('stepLine et stepArea', () => {
  const points = [
    { x: 0, y: 90 },
    { x: 30, y: 60 },
    { x: 300, y: 40 },
  ]

  it('trace des marches : le compte reste jusqu’au jour suivant, puis monte', () => {
    expect(stepLine(points)).toBe('M0 90 H30 V60 H300 V40')
  })

  it('ferme l’aire sous les marches jusqu’à la ligne de base', () => {
    expect(stepArea(points)).toBe('M0 90 H30 V60 H300 V40 V100 H0 Z')
  })
})
