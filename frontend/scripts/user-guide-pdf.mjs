// User guide as a PDF (npm run user-guide:pdf): doc/functional/user-guide.md and its screenshots
// (doc/functional/images/user-guide/) → HTML (marked, images embedded as data:) → PDF by headless Edge,
// written to public/user-guide.pdf and served with the front end. Run it again each time the guide or its screenshots
// change (doc/development/development.md). Variable EDGE: path of msedge.exe, if it is not in its usual place.
import { execFileSync } from 'node:child_process'
import { existsSync, mkdtempSync, readFileSync, rmSync, statSync, writeFileSync } from 'node:fs'
import { release, tmpdir } from 'node:os'
import { dirname, posix, relative, resolve } from 'node:path'
import { Marked } from 'marked'

const root = resolve(import.meta.dirname, '..')
const repo = resolve(root, '..')
const guide = resolve(repo, 'doc/functional/user-guide.md')
const output = resolve(root, 'public/user-guide.pdf')
const github = 'https://github.com/Eikoo33/D2RSaveManager/blob/main/'
const wsl = process.platform === 'linux' && /microsoft/i.test(release())
const edge =
  process.env.EDGE ??
  (wsl
    ? '/mnt/c/Program Files (x86)/Microsoft/Edge/Application/msedge.exe'
    : 'C:\\Program Files (x86)\\Microsoft\\Edge\\Application\\msedge.exe')

// Edge is a Windows program: from WSL, it needs Windows paths.
const forEdge = (path) => (wsl ? execFileSync('wslpath', ['-w', path], { encoding: 'utf8' }).trim() : path)

// file: URL of a Windows path, local (C:\…) or network (\\wsl.localhost\…)
const fileUrl = (path) => 'file:' + (path.startsWith('\\\\') ? '' : '///') + path.replaceAll('\\', '/')

// anchor of a heading, like GitHub: lower case, punctuation removed, spaces turned into hyphens
const slug = (text) =>
  text
    .toLowerCase()
    .replace(/<[^>]*>/g, '')
    .replace(/[^\p{L}\p{N}\s_-]/gu, '')
    .replace(/\s/g, '-')

// relative link to another document of the repository → GitHub link; internal anchor and absolute link unchanged
const rewriteLink = (href) => {
  if (/^([a-z]+:|#)/i.test(href)) return href
  const target = posix.normalize(posix.join('doc/functional', href))
  return github + target
}

const embedImage = (href) => {
  const file = resolve(dirname(guide), decodeURI(href))
  return `data:image/png;base64,${readFileSync(file).toString('base64')}`
}

const marked = new Marked({
  walkTokens(token) {
    if (token.type === 'link') token.href = rewriteLink(token.href)
    if (token.type === 'image') token.href = embedImage(token.href)
  },
  renderer: {
    heading({ tokens, depth }) {
      const html = this.parser.parseInline(tokens)
      return `<h${depth} id="${slug(html)}">${html}</h${depth}>\n`
    },
  },
})

const version = JSON.parse(readFileSync(resolve(root, 'package.json'), 'utf8')).version.replace(/\.0$/, '')
// the navigation line "[← Index](../../llm.md)" makes no sense on paper
const markdown = readFileSync(guide, 'utf8').replace(/^\[← Index\]\([^)]*\)\s*$/m, '')
const body = marked.parse(markdown)

const html = `<!doctype html>
<html lang="en">
<head>
<meta charset="utf-8">
<title>D2R Save Manager ${version}: user guide</title>
<style>
  @page { size: A4; margin: 18mm 16mm; }
  body { font: 10.5pt/1.5 'Segoe UI', Arial, sans-serif; color: #1a1a1a; background: #fff; }
  .title-page { height: 250mm; display: flex; flex-direction: column; justify-content: center; text-align: center;
    break-after: page; }
  .title-page h1 { font-size: 30pt; margin: 0 0 6mm; border: 0; }
  .title-page p { font-size: 15pt; margin: 2mm 0; color: #555; }
  h1, h2, h3, h4 { color: #6b3d0f; break-after: avoid; }
  h1 { font-size: 20pt; border-bottom: 1px solid #c9a46b; }
  h2 { font-size: 16pt; border-bottom: 1px solid #e3d2b2; margin-top: 8mm; }
  h3 { font-size: 13pt; }
  a { color: #1f5fa8; text-decoration: none; }
  code { font: 9pt Consolas, monospace; background: #f3f0ea; padding: 0 2px; border-radius: 2px; }
  pre { background: #f3f0ea; padding: 3mm; white-space: pre-wrap; break-inside: avoid; }
  pre code { padding: 0; }
  img { max-width: 100%; height: auto; display: block; margin: 3mm auto; border: 1px solid #ccc; break-inside: avoid; }
  p:has(> img) { break-inside: avoid; }
  table { border-collapse: collapse; width: 100%; font-size: 9pt; break-inside: avoid; }
  th, td { border: 1px solid #ccc; padding: 1mm 2mm; text-align: left; vertical-align: top; }
  th { background: #f3f0ea; }
  blockquote { margin: 0; padding-left: 4mm; border-left: 3px solid #c9a46b; color: #444; }
</style>
</head>
<body>
<section class="title-page">
  <h1>D2R Save Manager</h1>
  <p>User guide</p>
  <p>Version ${version}</p>
</section>
${body}
</body>
</html>
`

const work = mkdtempSync(resolve(tmpdir(), 'd2r-user-guide-'))
try {
  const page = resolve(work, 'user-guide.html')
  const pdf = resolve(work, 'user-guide.pdf')
  writeFileSync(page, html)
  if (!existsSync(edge)) throw new Error(`Edge introuvable : ${edge} (variable EDGE)`)
  execFileSync(edge, [
    '--headless=new',
    '--disable-gpu',
    '--no-pdf-header-footer',
    `--user-data-dir=${forEdge(resolve(work, 'profile'))}`,
    `--print-to-pdf=${forEdge(pdf)}`,
    fileUrl(forEdge(page)),
  ], { stdio: 'pipe' })
  if (!existsSync(pdf) || statSync(pdf).size === 0) throw new Error("Edge n'a pas produit le PDF")
  writeFileSync(output, readFileSync(pdf))
  console.log(`${relative(repo, output)} : ${statSync(output).size} octets`)
} finally {
  rmSync(work, { recursive: true, force: true })
}
