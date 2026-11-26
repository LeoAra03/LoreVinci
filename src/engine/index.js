import engine from './settings.js';
import { ensureState } from './state.js';
import { beforeTurn as directorBefore, afterTurn as directorAfter } from './director.js';

/** Bloque de estado opcional al pie (solo si SHOW_STATE=1). */
function footer(state) {
  if (!engine.showStateFooter) return '';
  return `\n\n> HP ${state.pc.hp.cur}/${state.pc.hp.max}${state.pc.conditions.length ? ` · ${state.pc.conditions.join(', ')}` : ''}`;
}

export async function beforeTurn(session, userText) {
  const state = ensureState(session);
  if (!engine.enabled) return { prompt: userText, death: false, passive: false };
  return directorBefore(state, userText, session.window);
}

export async function afterTurn(session, userText, assistantText) {
  const state = ensureState(session);
  if (!engine.enabled) return;
  await directorAfter(state, userText, assistantText);
}

export const decorate = (state, text) => text + footer(state);
export { ensureState };
export default { beforeTurn, afterTurn, decorate, ensureState };
