import type { ProgressPoint } from './api'

/**
 * Chart of the progress of the collection (CollectionProgressChart): scales and lines, in the coordinates of the
 * `viewBox` of the SVG (0 0 CHART_WIDTH CHART_HEIGHT), the vertical axis downwards as in SVG.
 * - x: true time scale, from the first day (0) to the last one (CHART_WIDTH); a single day is in the middle;
 * - y: from 0 found (CHART_HEIGHT, at the bottom) to the total of the catalogue (0, at the top): the height is the
 *   share found.
 */
export const CHART_WIDTH = 300
export const CHART_HEIGHT = 100

export interface ChartPoint {
  x: number
  y: number
}

const DAY_MS = 86_400_000

/** day `YYYY-MM-DD` as a number of days since 1970 (UTC: a change of the clocks does not shift the days) */
function dayNumber(date: string): number {
  return Date.parse(`${date}T00:00:00Z`) / DAY_MS
}

/** rounded to the hundredth, for short and stable paths */
function round(v: number): number {
  return Math.round(v * 100) / 100
}

/** points of the chart, one per day of the progress (at least one); `total` > 0 as soon as there is a point */
export function chartPoints(progress: ProgressPoint[], total: number): ChartPoint[] {
  const first = dayNumber(progress[0].date)
  const span = dayNumber(progress[progress.length - 1].date) - first
  return progress.map((p) => ({
    x: span === 0 ? CHART_WIDTH / 2 : round(((dayNumber(p.date) - first) * CHART_WIDTH) / span),
    y: round(CHART_HEIGHT - (p.found * CHART_HEIGHT) / total),
  }))
}

/** curve in steps: the count of a day stays until the next day, then rises at once */
export function stepLine(points: ChartPoint[]): string {
  const [start, ...rest] = points
  return [`M${start.x} ${start.y}`, ...rest.map((p) => `H${p.x} V${p.y}`)].join(' ')
}

/** area under the curve in steps, closed on the base line (0 found) */
export function stepArea(points: ChartPoint[]): string {
  return `${stepLine(points)} V${CHART_HEIGHT} H${points[0].x} Z`
}

/** the local day of a moment, as a number of days since 1970 like the days of the points */
const localDay = (moment: Date): number =>
  Date.UTC(moment.getFullYear(), moment.getMonth(), moment.getDate()) / DAY_MS

/**
 * number of finds of the last `days` days, today included (`Infinity`: since the beginning), from the points of the
 * progress. `today`: a moment of the current day. `takeOver`: a moment of the day the collection took over the items
 * already owned; that day does not count, a real find of that day neither. Null when the collection took over none
 */
export function foundSince(progress: ProgressPoint[], days: number, today: Date, takeOver: Date | null): number {
  const dayBefore = localDay(today) - days
  const leftOut = takeOver && localDay(takeOver)
  return progress.reduce((sum, { date, found }, i) => {
    const day = dayNumber(date)
    if (day <= dayBefore || day === leftOut) return sum
    return sum + found - (i === 0 ? 0 : progress[i - 1].found)
  }, 0)
}

/** periods of the pace of the finds, in the order of their choice, each with its number of days */
export const PACE_DAYS = { days7: 7, days30: 30, days90: 90, year: 365, all: Infinity }
export type PacePeriod = keyof typeof PACE_DAYS
