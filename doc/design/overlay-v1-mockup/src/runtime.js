// Draws the clickable mockup from its markup and its data, without any library.
// {{ path }} is a value given by renderVals(), <sc-if value> keeps its content when the value is true,
// <sc-for list as> repeats its content, onClick / onChange / onKeyDown / ref receive a function.
// The names stay inside this function: the script of the screen has its own.

(() => {
class Mockup {
  constructor(props) { this.props = props; this.state = {}; }
  setState(change) { this.state = { ...this.state, ...change }; this.draw(); }
}

const read = (path, scope) =>
  path === 'true' ? true : path === 'false' ? false : path.split('.').reduce((value, key) => value?.[key], scope);
const escapeHtml = (value) =>
  String(value).replace(/&/g, '&amp;').replace(/"/g, '&quot;').replace(/</g, '&lt;');

let handlers = [];

function fill(text, scope) {
  return text
    .replace(/ (ref|on[A-Z]\w+)="\{\{\s*([^}\s]+)\s*\}\}"/g, (_, name, path) =>
      ` data-${name.toLowerCase()}="${handlers.push(read(path, scope)) - 1}"`)
    .replace(/ checked="\{\{\s*([^}\s]+)\s*\}\}"/g, (_, path) => (read(path, scope) ? ' checked' : ''))
    .replace(/\{\{\s*([^}\s]+)\s*\}\}/g, (_, path) => escapeHtml(read(path, scope)));
}

function expand(markup, scope) {
  let html = '';
  let from = 0;
  const opening = /<(sc-if|sc-for)\b([^>]*)>/g;
  for (let tag; (tag = opening.exec(markup)); ) {
    html += fill(markup.slice(from, tag.index), scope);
    const same = new RegExp(`<(/?)${tag[1]}\\b[^>]*>`, 'g');
    same.lastIndex = opening.lastIndex;
    let end;
    for (let depth = 1; depth; depth += end[1] ? -1 : 1) end = same.exec(markup);
    const inside = markup.slice(opening.lastIndex, end.index);
    const value = read(tag[2].match(/(?:value|list)="\{\{\s*([^}\s]+)\s*\}\}"/)[1], scope);
    if (tag[1] === 'sc-for') {
      const name = tag[2].match(/as="(\w+)"/)[1];
      for (const item of value) html += expand(inside, { ...scope, [name]: item });
    } else if (value) html += expand(inside, scope);
    from = opening.lastIndex = same.lastIndex;
  }
  return html + fill(markup.slice(from), scope);
}

// changes only what differs, so that the field keeps the cursor and the lists keep their scroll
function patch(old, fresh) {
  if (old.nodeName !== fresh.nodeName) return old.replaceWith(fresh);
  if (old.nodeType !== Node.ELEMENT_NODE) {
    if (old.nodeValue !== fresh.nodeValue) old.nodeValue = fresh.nodeValue;
    return;
  }
  for (const { name } of [...old.attributes]) if (!fresh.hasAttribute(name)) old.removeAttribute(name);
  for (const { name, value } of fresh.attributes) if (old.getAttribute(name) !== value) old.setAttribute(name, value);
  if (old.nodeName === 'INPUT') {
    if (old.value !== fresh.value) old.value = fresh.value;
    old.checked = fresh.checked;
  }
  const before = [...old.childNodes];
  const after = [...fresh.childNodes];
  after.forEach((node, i) => (before[i] ? patch(before[i], node) : old.append(node)));
  before.slice(after.length).forEach((node) => node.remove());
}

function show(Component) {
  const root = document.getElementById('screen');
  const markup = document.getElementById('markup').textContent;
  const asked = new URLSearchParams(location.search);
  // ?start=<state> opens the screen in this state, &crop shows its middle only (1280 x 800)
  const screen = new Component({ start: asked.get('start') ?? 'rest' });
  if (asked.has('crop')) document.body.style.cssText = 'width:1280px;height:800px;overflow:hidden';
  if (asked.has('crop')) root.style.marginLeft = '-640px';
  screen.draw = () => {
    handlers = [];
    const fresh = root.cloneNode(false);
    fresh.innerHTML = expand(markup, screen.renderVals());
    patch(root, fresh);
    root.querySelectorAll('[data-ref]').forEach((element) => handlers[element.dataset.ref](element));
  };
  for (const [event, name] of [['click', 'onclick'], ['input', 'onchange'], ['keydown', 'onkeydown']])
    root.addEventListener(event, (e) => {
      const element = e.target.closest(`[data-${name}]`);
      if (!element) return;
      Object.defineProperty(e, 'currentTarget', { value: element });
      handlers[element.dataset[name]](e);
    });
  screen.draw();
}

Object.assign(window, { Mockup, show });
})();
