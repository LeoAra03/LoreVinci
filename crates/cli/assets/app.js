const app = document.getElementById('app');
const toastEl = document.getElementById('toast');

const state = { preset: null, project: null, chapter: null, busy: false };

function toast(msg, ms = 2600) {
  toastEl.textContent = msg;
  toastEl.hidden = false;
  clearTimeout(toast._t);
  toast._t = setTimeout(() => (toastEl.hidden = true), ms);
}

async function api(path, method = 'GET', body) {
  const r = await fetch(path, {
    method,
    headers: body ? { 'content-type': 'application/json' } : {},
    body: body ? JSON.stringify(body) : undefined,
  });
  if (!r.ok) throw new Error((await r.text()) || r.status);
  return r.json();
}

function el(tag, cls, text) {
  const n = document.createElement(tag);
  if (cls) n.className = cls;
  if (text != null) n.textContent = text;
  return n;
}

function face(seed, name, cls = '') {
  const n = el('div', 'face ' + cls);
  const h = (seed || 1) >>> 0;
  const a = h % 360, b = (h >> 9) % 360;
  n.style.background = `linear-gradient(140deg,hsl(${a} 65% 42%),hsl(${b} 70% 26%))`;
  n.textContent = (name || '?').split(/\s+/).map(w => w[0]).slice(0, 2).join('').toUpperCase();
  return n;
}

const RISK = { safe: 'segura', bold: 'arriesgada' };

/* ---------- Cartel ---------- */
async function home() {
  app.replaceChildren();
  const hero = el('section', 'hero');
  hero.append(
    el('h1', 'tilt', 'El Circo Digital'),
    el('p', '', 'Escribe una novela o entra a la carpa. Los personajes deciden solos, recuerdan y mienten. El mundo sigue girando cuando cierras la pestaña.'),
  );
  const go = el('button', 'btn red', 'Entrar a la función');
  go.onclick = () => createPlay();
  const wr = el('button', 'btn ghost', 'Abrir el estudio');
  wr.onclick = () => { location.href = '/studio'; };
  const row = el('div', 'act');
  row.append(go, wr);
  hero.append(row);
  app.append(hero);

  const mq = el('div', 'marquee');
  const span = el('span', '', '¡Pasen, pasen! · Canon antes que modelo · Cada personaje solo sabe lo que ve · El suelo se come a quien olvida su nombre · ');
  span.textContent += span.textContent;
  mq.append(span);
  app.append(mq);

  const list = await api('/api/projects');
  const h = el('h2', '', 'Funciones guardadas');
  app.append(h);
  if (!list.length) {
    app.append(el('p', '', 'Todavía no hay nada. El cartel está en blanco.'));
  }
  const grid = el('div', 'grid');
  for (const p of list) {
    const card = el('article', 'stub');
    card.append(
      el('div', 'meta', p.mode === 'write' ? 'estudio' : 'función'),
      el('h3', '', p.title),
      el('div', 'meta', `${p.world} · turno ${p.turn}${p.words ? ' · ' + p.words + ' palabras' : ''}`),
    );
    const open = el('button', 'btn', p.mode === 'write' ? 'Abrir estudio' : 'Volver a la carpa');
    open.onclick = () => { location.href = p.mode === 'write' ? '/studio?id=' + p.id : '/play?id=' + p.id; };
    card.append(open);
    grid.append(card);
  }
  app.append(grid);

  const extras = el('div', 'act');
  const imp = el('button', 'btn ghost', 'Importar manuscrito');
  imp.onclick = () => { location.href = '/import'; };
  const gde = el('button', 'btn ghost', 'Guía de primeros pasos');
  gde.onclick = () => { location.href = '/guide'; };
  extras.append(imp, gde);
  app.append(extras);

  const presets = await api('/api/presets');
  app.append(el('h2', '', 'Carteles disponibles'));
  const pg = el('div', 'grid');
  for (const pr of presets) {
    const c = el('article', 'stub');
    c.append(el('h3', '', pr.title), el('div', 'meta', pr.genre), el('p', '', pr.premise));
    const b = el('button', 'btn ghost', 'Montar');
    b.onclick = () => { state.preset = pr.id; showCreate(pr.title); };
    c.append(b);
    pg.append(c);
  }
  app.append(pg);
  app.append(el('footer', '', 'LoreVinci 3.0 · datos en data/ · sin conexión funciona en modo plantilla'));
}

async function createPlay() {
  const presets = await api('/api/presets');
  showCreate(presets[0].title, presets[0].id, 'play');
}

function showCreate(defaultTitle = '', preset = null, mode = 'play') {
  state.preset = preset;
  app.replaceChildren();
  const h = el('h1', '', mode === 'play' ? 'Montar la carpa' : 'Abrir cuaderno');
  const title = el('input');
  title.placeholder = 'Título';
  title.value = defaultTitle;
  const player = el('input');
  player.placeholder = 'Tu nombre';
  const prem = el('textarea');
  prem.placeholder = 'Premisa (solo si montas un mundo propio)';
  prem.rows = 3;
  const sel = el('select');
  sel.append(new Option('Usar un cartel existente', 'preset'), new Option('Mundo propio', 'own'));
  sel.value = preset ? 'preset' : 'own';
  prem.style.display = sel.value === 'own' ? '' : 'none';
  sel.onchange = () => { prem.style.display = sel.value === 'own' ? '' : 'none'; };

  const go = el('button', 'btn red', 'Que empiece');
  go.onclick = async () => {
    go.disabled = true;
    try {
      const body = {
        mode, title: title.value || 'Sin título', player: player.value || 'Tú',
        premise: prem.value,
        preset: sel.value === 'preset' ? (state.preset || 'circo') : '',
      };
      const { id } = await api('/api/projects', 'POST', body);
      location.href = mode === 'play' ? '/play?id=' + id : '/studio?id=' + id;
    } catch (e) {
      toast('No se pudo montar: ' + e.message);
      go.disabled = false;
    }
  };

  app.append(h, title, el('p', '', 'Cartel'), sel, prem, player, el('div', 'act'));
  app.querySelector('.act').append(go);
}

/* ---------- Función ---------- */
async function play() {
  const id = new URLSearchParams(location.search).get('id');
  if (!id) {
    const list = await api('/api/projects');
    const p = list.find(x => x.mode === 'play');
    if (p) { location.replace('/play?id=' + p.id); return; }
    showCreate('', 'circo', 'play');
    return;
  }

  const p = await api('/api/projects/' + id);
  state.project = p;
  app.replaceChildren();

  const hud = el('div', 'hud');
  for (const c of p.world.clocks) {
    const w = el('div', 'clock');
    w.append(el('span', '', `${c.key} ${c.n}/${c.max}`));
    const bar = el('div', 'bar');
    const i = el('i');
    i.style.width = Math.round(c.ratio * 100) + '%';
    bar.append(i);
    w.append(bar);
    hud.append(w);
  }
  const d = el('div', '', p.turn ? 'Turno ' + p.turn : 'Entrada');
  d.style.marginLeft = 'auto';
  hud.append(d);

  const stage = el('div', 'stage');
  stage.append(hud);

  const sp = el('div', 'sp');
  for (const c of p.world.cast) {
    const f = face(c.portrait, c.name, c.alive ? (c.onstage ? '' : 'off') : 'dead');
    f.title = `${c.name} · ${c.role} · ${c.mood}`;
    f.onclick = async () => {
      if (c.ghost) return;
      await api(`/api/projects/${id}/npc`, 'POST', { id: c.id });
      play();
    };
    sp.append(f);
  }
  stage.append(sp);
  app.append(stage);

  const dlg = el('div', 'dlg');
  const last = [...p.log].reverse().find(e => e.kind === 'prose' || e.kind === 'line' || e.kind === 'host');
  dlg.append(el('div', 'who', last?.speaker || p.world.title));
  dlg.append(el('div', '', last?.text || p.host_line));
  app.append(dlg);

  const pick = el('div', 'pick');
  for (const s of p.suggestions) {
    const b = el('button');
    b.append(document.createTextNode(s.text));
    b.append(el('span', 'risk', RISK[s.risk] || s.risk));
    b.onclick = () => send(id, s.text, s.risk, true);
    pick.append(b);
  }
  app.append(pick);

  const act = el('div', 'act');
  const inp = el('input');
  inp.placeholder = 'Qué haces';
  inp.onkeydown = (e) => { if (e.key === 'Enter') act.querySelector('.go').click(); };
  const go = el('button', 'btn go', 'Actuar');
  go.onclick = () => send(id, inp.value, 'bold', false);
  act.append(inp, go);
  app.append(act);

  if (p.warnings?.length) app.append(el('p', '', 'Aviso: ' + p.warnings.join(' · ')));
  app.append(el('footer', '', `${p.world.premise} · elenco vivo: ${p.world.cast.filter(c => c.alive).length}`));
}

async function send(id, action, risk, roll) {
  if (state.busy) return;
  state.busy = true;
  const dlg = document.querySelector('.dlg');
  const body = dlg?.querySelector('div:last-child');
  if (body) { body.textContent = ''; body.classList.add('glitch'); }

  try {
    const r = await fetch(`/api/projects/${id}/turn`, {
      method: 'POST',
      headers: { 'content-type': 'application/json' },
      body: JSON.stringify({ action, risk, roll }),
    });
    const reader = r.body.getReader();
    const dec = new TextDecoder();
    let buf = '';
    let text = '';

    while (true) {
      const { value, done } = await reader.read();
      if (done) break;
      buf += dec.decode(value, { stream: true });
      const parts = buf.split('\n\n');
      buf = parts.pop();
      for (const part of parts) {
        const ev = /event: (\w+)/.exec(part)?.[1];
        const data = JSON.parse(/data: (.*)/.exec(part)?.[1] || '{}');
        if (ev === 'draft') { text = data.prose; if (body) body.textContent = text; }
        if (ev === 'token') { text += data.t; if (body) body.textContent = text; }
        if (ev === 'replace') { text = data.prose; if (body) body.textContent = text; }
        if (ev === 'death') { toast('SALIDA POR LA TRAMPA: ' + data.epitaph, 5000); document.querySelector('.stage')?.classList.add('glitch'); }
        if (ev === 'state' && data.mood) document.body.dataset.mood = data.mood;
        if (ev === 'done') { /* fin */ }
      }
    }
    if (body) body.classList.remove('glitch');
    await play();
  } catch (e) {
    toast('Se cayó el número: ' + e.message);
  } finally {
    state.busy = false;
  }
}

/* ---------- Estudio ---------- */
async function studio() {
  const id = new URLSearchParams(location.search).get('id');
  if (!id) {
    const list = (await api('/api/projects')).filter(p => p.mode === 'write');
    if (list.length) { location.replace('/studio?id=' + list[0].id); return; }
    showCreate('', null, 'write');
    return;
  }

  const p = await api('/api/projects/' + id);
  state.project = p;
  app.replaceChildren();

  const head = el('div', 'act');
  head.append(el('h1', '', p.title));
  const imp = el('button', 'btn ghost', 'Importar manuscrito');
  imp.onclick = () => { location.href = '/import'; };
  const exp = el('button', 'btn ghost', 'Exportar EPUB');
  exp.onclick = () => { location.href = `/api/projects/${id}/export?fmt=epub`; };
  head.append(imp, exp);
  app.append(head);
  app.append(el('p', '', `${p.words} palabras · ${p.chapters.length} capítulos · ${p.world.premise}`));

  const cols = el('div', 'cols');
  const left = el('aside');
  left.append(el('h3', '', 'Esquema'));
  const ol = el('div', 'list');
  p.chapters.forEach((c, i) => {
    const b = el('button', c.id === state.chapter ? 'on' : '', `${i + 1}. ${c.title}`);
    b.onclick = () => { state.chapter = c.id; studio(); };
    ol.append(b);
  });
  left.append(ol);
  const re = el('button', 'btn ghost', 'Rehacer esquema');
  re.onclick = async () => { await api(`/api/projects/${id}/outline`, 'POST', { n: 8 }); state.chapter = null; studio(); };
  left.append(re);

  const right = el('section');
  const ch = p.chapters.find(c => c.id === state.chapter);
  if (!ch) {
    right.append(el('p', '', 'Elige un capítulo.'));
  } else {
    right.append(el('h2', '', ch.title));
    right.append(el('div', 'meta', `${ch.status} · ${ch.words} palabras`));
    const ta = el('textarea');
    ta.rows = 18;
    ta.value = ch.paragraphs.join('\n\n');
    right.append(ta);

    const row = el('div', 'act');
    const draft = el('button', 'btn red', 'Escribir capítulo');
    draft.onclick = async () => { await api(`/api/projects/${id}/chapter`, 'POST', { id: ch.id, op: 'draft' }); studio(); };
    const save = el('button', 'btn', 'Guardar');
    save.onclick = async () => {
      await api(`/api/projects/${id}/chapter`, 'POST', { id: ch.id, op: 'save', paragraphs: ta.value.split(/\n{2,}/) });
      toast('Guardado');
    };
    row.append(draft, save);
    for (const op of ['polish', 'tighten', 'expand', 'reframe']) {
      const b = el('button', 'btn ghost', op);
      b.onclick = async () => {
        await api(`/api/projects/${id}/chapter`, 'POST', { id: ch.id, op: 'revise', op2: op });
        studio();
      };
      row.append(b);
    }
    right.append(row);
  }
  cols.append(left, right);
  app.append(cols);
}

/* ---------- Importar manuscrito ---------- */
async function importForm() {
  app.replaceChildren();
  const wrap = el('section', 'guide');
  wrap.append(el('h1', '', 'Importar manuscrito'));
  wrap.append(el('p', '', 'Acepta texto plano o Markdown. El contenido se divide por encabezados («#», «Capítulo N», «Prólogo», «Epílogo»); sin encabezados, se agrupa en capítulos de unos 900 palabras. El resultado se abre en el Estudio, listo para seguir editando. Nada sale de tu máquina.'));

  const title = el('input');
  title.placeholder = 'Título del proyecto';
  const file = el('input');
  file.type = 'file';
  file.accept = '.md,.markdown,.txt,.text';
  const ta = el('textarea');
  ta.rows = 16;
  ta.placeholder = 'Contenido del manuscrito';
  file.onchange = async () => {
    const f = file.files && file.files[0];
    if (!f) return;
    ta.value = await f.text();
    if (!title.value) title.value = f.name.replace(/\.(md|markdown|txt|text)$/i, '');
  };

  const go = el('button', 'btn red', 'Importar');
  go.onclick = async () => {
    go.disabled = true;
    try {
      const { id, chapters, words } = await api('/api/import', 'POST', {
        title: title.value || 'Manuscrito',
        text: ta.value,
      });
      toast(`Importado: ${chapters} capítulos, ${words} palabras`);
      location.href = '/studio?id=' + id;
    } catch (e) {
      toast('No se pudo importar: ' + e.message);
      go.disabled = false;
    }
  };

  wrap.append(title, el('p', '', 'Archivo'), file, el('p', '', 'Contenido'), ta, el('div', 'act'));
  wrap.querySelector('.act').append(go);
  app.append(wrap);
}

/* ---------- Guía de primeros pasos ---------- */
function guide() {
  app.replaceChildren();
  const wrap = el('section', 'guide');
  wrap.append(el('h1', '', 'Guía de primeros pasos'));
  wrap.append(el('p', '', 'LoreVinci tiene dos modos de trabajo sobre el mismo proyecto: la Función, para jugar una novela visual con tiradas y personajes vivos, y el Estudio, para escribir y revisar capítulos. Esta guía recorre lo necesario para empezar.'));

  const sections = [
    ['1. Crear un proyecto', [
      'Desde el cartel, «Montar» prepara un mundo con su elenco, sus leyes y sus relojes; «Mundo propio» parte de una premisa que tú escribes. Elige modo Función para jugar o modo Estudio para escribir.',
    ]],
    ['2. La Función', [
      'Escribes la acción del jugador y el motor resuelve la escena: describe el lugar, mueve a los personajes presentes y cierra con un gancho. Los personajes tienen agenda, ánimo y memoria; deciden solos, incluso cuando no están en escena. Pulsa un retrato para entrar o salir de escena.',
    ]],
    ['3. Las tiradas de d100', [
      'Cada acción puede resolverse con una tirada. El riesgo fija el objetivo: segura (objetivo alto) o arriesgada (objetivo bajo). El margen decide entre pifia, fallo, a medias, éxito y crítico. Tres fracasos seguidos cobran su precio en el elenco.',
    ]],
    ['4. El canon', [
      'Lo que ocurre se anota como hechos con peso. Las leyes del mundo no se contradicen: si el texto las respeta, el motor lo advierte antes de enseñártelo. Lo que dicen los personajes puede entrar marcado como dudoso.',
    ]],
    ['5. El Estudio', [
      'El esquema organiza el libro en actos y capítulos. Cada capítulo se redacta desde su objetivo y se revisa con cuatro operaciones: pulir, recortar, expandir y reordenar. El recuento de palabras y el estado de cada capítulo están siempre a la vista.',
    ]],
    ['6. Importar un manuscrito', [
      'Si ya tienes texto escrito, usa «Importar manuscrito»: acepta texto plano o Markdown, divide por encabezados o por capítulos numerados y abre el resultado en el Estudio, listo para seguir editando.',
    ]],
    ['7. Narración con modelo (opcional)', [
      'Sin configurar nada, el motor escribe en modo plantilla y todo funciona sin conexión. En Ajustes puedes indicar la URL base de un endpoint compatible con OpenAI, el modelo y la clave: la narrativa la escribe el modelo y el estado lo sigue llevando el motor. La clave se guarda solo en tu equipo.',
    ]],
    ['8. Exportar', [
      'El Estudio exporta el manuscrito completo en Markdown, HTML o EPUB. Los archivos se generan en el momento y no salen de tu máquina.',
    ]],
    ['9. Tus datos', [
      'Los proyectos, el canon y la configuración viven en la carpeta data/, ignorada por el control de versiones. Puedes borrarla entera para una instalación limpia.',
    ]],
    ['10. Instalación y desinstalación', [
      'Con «lv setup» el programa se instala en tu perfil, crea el acceso directo en el menú y el escritorio, y deja el comando disponible en la terminal. Sin privilegios de administrador.',
      'Con «lv uninstall» se retira todo: accesos directos, PATH, binario y datos. Con «lv uninstall --keep-data» se conservan tus proyectos y se te indica dónde quedan.',
    ]],
  ];
  for (const [h, paras] of sections) {
    wrap.append(el('h2', '', h));
    for (const t of paras) wrap.append(el('p', '', t));
  }
  wrap.append(el('footer', '', 'LoreVinci 3.0 · Guía de primeros pasos'));
  app.append(wrap);
}

/* ---------- Fichero ---------- */
async function codex() {
  const id = new URLSearchParams(location.search).get('id');
  const list = await api('/api/projects');
  if (!id) {
    if (!list.length) { app.replaceChildren(el('h1', '', 'Fichero'), el('p', '', 'Nada anotado.')); return; }
    location.replace('/codex?id=' + list[0].id);
    return;
  }
  const p = await api('/api/projects/' + id);
  app.replaceChildren();
  app.append(el('h1', '', 'Fichero: ' + p.title));

  app.append(el('h2', '', 'Leyes'));
  for (const l of p.world.laws) app.append(el('p', '', '· ' + l));

  app.append(el('h2', '', 'Elenco'));
  for (const c of p.world.cast) {
    const m = el('div', 'mind');
    m.append(el('b', '', c.name), document.createTextNode(` — ${c.role}`));
    m.append(el('div', '', `ánimo ${c.mood} · confianza ${c.trust} · tensión ${c.tension}`));
    m.append(el('div', '', `quiere ${c.want} · teme ${c.fear}`));
    for (const a of c.agenda) m.append(el('div', '', (a.done ? 'Realizado: ' : 'Pendiente: ') + a.text));
    app.append(m);
  }

  app.append(el('h2', '', 'Canon'));
  for (const f of p.facts) {
    app.append(el('p', '', `${'●'.repeat(f.weight)}${f.doubt ? ' (dudoso)' : ''} ${f.text}`));
  }
}

/* ---------- Ajustes ---------- */
async function settings() {
  const c = await api('/api/config');
  const wrap = el('div');
  wrap.append(el('h1', '', 'Ajustes'));
  wrap.append(el('p', '', 'Sin modelo funciona en modo plantilla. Con un endpoint compatible OpenAI, la narrativa la escribe el modelo y el motor pone el estado.'));
  const base = el('input'); base.placeholder = 'https://api.openai.com/v1'; base.value = c.base_url;
  const model = el('input'); model.placeholder = 'modelo'; model.value = c.model;
  const key = el('input'); key.type = 'password'; key.placeholder = c.has_key ? 'clave guardada' : 'sk-...';
  const save = el('button', 'btn', 'Guardar');
  save.onclick = async () => {
    await api('/api/config', 'POST', { base_url: base.value, model: model.value, key: key.value });
    toast('Ajustes guardados');
  };
  wrap.append(base, model, key, el('div', 'act'));
  wrap.querySelector('.act').append(save);
  app.replaceChildren(wrap);
}

/* ---------- router ---------- */
function nav() {
  document.querySelectorAll('[data-nav]').forEach(a => {
    a.classList.toggle('on', a.getAttribute('href') === location.pathname);
  });
  const p = location.pathname;
  if (p === '/studio') studio();
  else if (p === '/play') play();
  else if (p === '/codex') codex();
  else if (p === '/guide') guide();
  else if (p === '/import') importForm();
  else home();
}

document.getElementById('gear').onclick = settings;
window.addEventListener('popstate', nav);
document.addEventListener('click', (e) => {
  const a = e.target.closest('a[href^="/"]');
  if (a && !a.dataset.dl) {
    e.preventDefault();
    history.pushState({}, '', a.href);
    nav();
  }
});
nav();
