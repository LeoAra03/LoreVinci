// src/net/adapters/puter.js
export const puterAdapter = {
  chat({ messages, model }) {
    return (async function* () {
      const r = await puter.ai.chat(messages, { model, stream: true });
      for await (const part of r) if (part?.text) yield part.text;
    })();
  },
};
