export const $ = (s, r = document) => r.querySelector(s);
export const $$ = (s, r = document) => [...r.querySelectorAll(s)];

export function el(tag, attrs = {}, ...kids) {
  const n = document.createElement(tag);
  for (const [k, v] of Object.entries(attrs)) {
    if (k === 'class') n.className = v;
    else if (k === 'html') n.innerHTML = v;
    else if (k.startsWith('on')) n.addEventListener(k.slice(2), v);
    else n.setAttribute(k, v);
  }
  for (const kid of kids) n.append(kid?.nodeType ? kid : document.createTextNode(kid));
  return n;
}

export function sheet(title, body, buttons = []) {
  const m = $('#modal');
  m.innerHTML = '';
  const s = el('div', { class: 'sheet', role: 'document' });
  s.append(el('h2', {}, title), body);
  if (buttons.length) {
    const row = el('div', { class: 'rowb' });
    for (const b of buttons) row.append(el('button', { class: 'btn' + (b.p ? ' p' : ''), onclick: b.fn }, b.t));
    s.append(row);
  }
  m.append(s);
  m.classList.remove('hide');
  m.onclick = (e) => { if (e.target === m) close(); };
  m.querySelector('button, input, textarea')?.focus();
  return s;
}

export function close() {
  const m = $('#modal');
  m.classList.add('hide');
  m.innerHTML = '';
}
