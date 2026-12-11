import * as memory from './memory.js';
import * as canon from './canon.js';
import * as npc from './npc.js';
import * as clocks from './clocks.js';

export async function build(run, dials) {
  const [l0, l1, l2, l3, facts, cast, clockList] = await Promise.all([
    memory.l0(run.id),
    memory.l1(run.id),
    memory.l2(run.id),
    memory.l3(run.id),
    canon.list(run.id),
    npc.onstage(run.id),
    clocks.ensure(run.id)
  ]);

  const lines = [];
  lines.push(`[INTENSIDAD: violencia ${dials.violence}, romance ${dials.romance}, explicitud ${dials.explicitness}, ritmo ${dials.pacing}]`);
  lines.push('');
  lines.push('## CANON (manda sobre todo lo demás)');
  lines.push(facts.length ? canon.render(facts) : '- (vacío)');
  if (l3.length) {
    lines.push('', '## BIBLIA');
    for (const b of l3) for (const x of b.bullets) lines.push(`- ${x}`);
  }
  if (l2.length) {
    lines.push('', '## ARCOS');
    for (const d of l2.slice(-3)) lines.push(`- ${d.text}`);
  }
  if (l1.length) {
    lines.push('', '## ESCENAS');
    for (const d of l1.slice(-4)) lines.push(`- ${d.text}`);
  }
  lines.push('', '## REPARTO EN ESCENA');
  lines.push(cast.length ? npc.render(cast) : '(nadie)');
  lines.push('', '## RELOJES');
  lines.push(clocks.render(clockList));
  lines.push('', '## TURNO LITERAL');
  for (const m of l0) lines.push(`${m.role === 'user' ? 'JUGADOR' : 'NARRADOR'}: ${m.text}`);
  return lines.join('\n');
}
