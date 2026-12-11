export async function sha256(text) {
  const buf = new TextEncoder().encode(text);
  const d = await crypto.subtle.digest('SHA-256', buf);
  return [...new Uint8Array(d)].map((b) => b.toString(16).padStart(2, '0')).join('');
}

export async function signPayload(obj) {
  const canon = JSON.stringify(obj, Object.keys(obj).sort());
  return { payload: obj, hash: await sha256(canon), at: Date.now(), v: 1 };
}

export async function verifyPayload(env) {
  const { hash, payload } = env || {};
  if (!hash || !payload) return false;
  const canon = JSON.stringify(payload, Object.keys(payload).sort());
  return (await sha256(canon)) === hash;
}
