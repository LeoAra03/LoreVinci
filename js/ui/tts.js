let voices = [];

export function init() {
  if (!('speechSynthesis' in window)) return;
  voices = speechSynthesis.getVoices();
  speechSynthesis.onvoiceschanged = () => { voices = speechSynthesis.getVoices(); };
}

export function speak(text, voice = { pitch: 1, rate: 1 }) {
  if (!('speechSynthesis' in window)) return;
  if (!voices.length) voices = speechSynthesis.getVoices();
  const u = new SpeechSynthesisUtterance(text.slice(0, 300));
  u.pitch = voice.pitch ?? 1;
  u.rate = voice.rate ?? 1;
  u.lang = 'es-ES';
  const v = voices.find((x) => x.lang.startsWith('es'));
  if (v) u.voice = v;
  speechSynthesis.cancel();
  speechSynthesis.speak(u);
}

export function stop() {
  if ('speechSynthesis' in window) speechSynthesis.cancel();
}
