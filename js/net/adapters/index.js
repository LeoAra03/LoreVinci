import * as openai from './openai.js';
import * as openrouter from './openrouter.js';
import * as groq from './groq.js';
import * as ollama from './ollama.js';
import * as puter from './puter.js';
import * as template from './template.js';

export const ADAPTERS = { openai, openrouter, groq, ollama, puter, template };

export const SCORES = {
  prose: { openrouter: 5, openai: 5, groq: 3, puter: 2, ollama: 2, template: 0 },
  json: { openai: 5, openrouter: 4, groq: 4, ollama: 2, template: 0 },
  quick: { groq: 5, openrouter: 4, openai: 3, ollama: 3, template: 1 },
  image: { openai: 4, openrouter: 3, puter: 3, template: 0 }
};

export function ranked(task) {
  return Object.entries(SCORES[task] || SCORES.quick)
    .sort((a, b) => b[1] - a[1])
    .map(([name, score]) => ({ name, score, fn: ADAPTERS[name] }));
}
