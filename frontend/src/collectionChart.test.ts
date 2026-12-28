/** @module-tag unit */
import { describe, expect, it } from 'vitest'
import { CHART_HEIGHT, CHART_WIDTH, chartPoints, foundSince, stepArea, stepLine } from './collectionChart'

describe('chartPoints', () => {
  it('puts the days on a true time scale, from 0 to the width', () => {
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

  it('sets the height to the share of the total, rounded to the hundredth', () => {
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

  it('counts in calendar days, even when the clocks change', () => {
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

  it('puts the point of a single day in the middle', () => {
    expect(chartPoints([{ date: '2026-12-01', found: 5 }], 10)).toEqual([{ x: CHART_WIDTH / 2, y: CHART_HEIGHT / 2 }])
  })
})

describe('stepLine and stepArea', () => {
  const points = [
    { x: 0, y: 90 },
    { x: 30, y: 60 },
    { x: 300, y: 40 },
  ]

  it('draws steps: the count stays until the next day, then rises', () => {
    expect(stepLine(points)).toBe('M0 90 H30 V60 H300 V40')
  })

  it('closes the area under the steps down to the base line', () => {
    expect(stepArea(points)).toBe('M0 90 H30 V60 H300 V40 V100 H0 Z')
  })
})

describe('foundSince', () => {
  const progress = [
    { date: '2026-12-01', found: 10 },
    { date: '2026-12-24', found: 40 },
    { date: '2026-12-25', found: 45 },
    { date: '2026-12-30', found: 60 },
  ]
  /** just after midnight for the user: the day is the one of the user, not the one of UTC */
  const today = new Date(2026, 11, 31, 0, 30)

  it('counts the finds of the last days, today included', () => {
    // the last 7 days start on 25 December: the count of the evening of the 24th is left out
    expect(foundSince(progress, 7, today, null)).toBe(20)
    expect(foundSince(progress, 8, today, null)).toBe(50)
  })

  it('starts from the last known count when the day before the period has no point', () => {
    expect(foundSince(progress, 3, today, null)).toBe(15)
    expect(foundSince(progress, 20, today, null)).toBe(50)
  })

  it('counts nothing when the last find is older than the period', () => {
    expect(foundSince(progress, 1, today, null)).toBe(0)
  })

  it('counts every find when the collection is younger than the period, or without a limit', () => {
    expect(foundSince(progress, 90, today, null)).toBe(60)
    expect(foundSince(progress, Infinity, today, null)).toBe(60)
  })

  it('leaves out the day of the take-over, wherever it is in the progress', () => {
    // the items already owned have the date of the take-over; the Chronicle gives older finds
    const takeOver = new Date(2026, 11, 24, 23, 30)
    expect(foundSince(progress, Infinity, today, takeOver)).toBe(30)
    expect(foundSince(progress, 8, today, takeOver)).toBe(20)
    // the take-over is older than the period
    expect(foundSince(progress, 7, today, takeOver)).toBe(20)
    expect(foundSince(progress, Infinity, today, new Date(2026, 11, 1, 0, 30))).toBe(50)
  })
})
