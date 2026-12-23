// Coverage gate of the front end: each file of src/ is covered at 100% (lines and branches), except those of
// coverage-ledger.txt. It is an exact set, as on the backend side (CoverageLedgerTest). An incomplete file absent from
// the ledger makes the gate fail. A file of the ledger that became complete does too (it must be removed from it).
import { readFileSync } from 'node:fs'
import { relative, resolve } from 'node:path'

const root = resolve(import.meta.dirname, '..')
const summary = JSON.parse(readFileSync(resolve(root, 'coverage/coverage-summary.json'), 'utf8'))

const ledger = new Map()
const problems = []
readFileSync(resolve(root, 'coverage-ledger.txt'), 'utf8')
  .split(/\r?\n/)
  .forEach((line, i) => {
    const l = line.trim()
    if (!l || l.startsWith('#')) return
    const sep = l.lastIndexOf(' | ')
    const file = (sep < 0 ? l : l.slice(0, sep)).trim()
    if (sep < 0 || !l.slice(sep + 3).trim()) problems.push(`coverage-ledger.txt:${i + 1} without a justification: ${file}`)
    if (ledger.has(file)) problems.push(`listed twice: ${file}`)
    ledger.set(file, true)
  })

const files = new Set()
for (const [abs, s] of Object.entries(summary)) {
  if (abs === 'total') continue
  const file = relative(root, abs).replaceAll('\\', '/')
  files.add(file)
  const complete = s.lines.pct === 100 && s.branches.pct === 100
  if (!complete && !ledger.has(file))
    problems.push(`not covered at 100% (lines ${s.lines.pct}%, branches ${s.branches.pct}%): ${file}`)
  if (complete && ledger.has(file)) problems.push(`covered at 100%, remove it from coverage-ledger.txt: ${file}`)
}
for (const file of ledger.keys())
  if (!files.has(file)) problems.push(`unknown file (renamed or deleted?): ${file}`)

if (problems.length) {
  console.error(`${problems.length} gap(s) with coverage-ledger.txt:\n  ${problems.join('\n  ')}`)
  process.exit(1)
}
console.log(`Coverage gate: ${files.size} files, ${ledger.size} in the ledger, no gap.`)
