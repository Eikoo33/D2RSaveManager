import type { ProgressPoint } from './api'

/**
 * Graphique de la progression de la collection (CollectionProgressChart) : échelles et tracé, en coordonnées de la
 * `viewBox` du SVG (0 0 CHART_WIDTH CHART_HEIGHT), l'axe vertical vers le bas comme en SVG.
 * - x : vraie échelle de temps, du premier jour (0) au dernier (CHART_WIDTH) ; un seul jour au milieu ;
 * - y : de 0 trouvé (CHART_HEIGHT, en bas) au total du catalogue (0, en haut) : la hauteur est la part trouvée.
 */
export const CHART_WIDTH = 300
export const CHART_HEIGHT = 100

export interface ChartPoint {
  x: number
  y: number
}

const DAY_MS = 86_400_000

/** jour `YYYY-MM-DD` en nombre de jours depuis 1970 (UTC : un changement d'heure ne décale pas les jours) */
function dayNumber(date: string): number {
  return Date.parse(`${date}T00:00:00Z`) / DAY_MS
}

/** arrondi au centième, pour des chemins courts et stables */
function round(v: number): number {
  return Math.round(v * 100) / 100
}

/** points du graphique, un par jour de la progression (au moins un) ; `total` > 0 dès qu'il y a un point */
export function chartPoints(progress: ProgressPoint[], total: number): ChartPoint[] {
  const first = dayNumber(progress[0].date)
  const span = dayNumber(progress[progress.length - 1].date) - first
  return progress.map((p) => ({
    x: span === 0 ? CHART_WIDTH / 2 : round(((dayNumber(p.date) - first) * CHART_WIDTH) / span),
    y: round(CHART_HEIGHT - (p.found * CHART_HEIGHT) / total),
  }))
}

/** courbe en marches : le compte d'un jour reste jusqu'au jour suivant, puis monte d'un coup */
export function stepLine(points: ChartPoint[]): string {
  const [start, ...rest] = points
  return [`M${start.x} ${start.y}`, ...rest.map((p) => `H${p.x} V${p.y}`)].join(' ')
}

/** aire sous la courbe en marches, fermée sur la ligne de base (0 trouvé) */
export function stepArea(points: ChartPoint[]): string {
  return `${stepLine(points)} V${CHART_HEIGHT} H${points[0].x} Z`
}
