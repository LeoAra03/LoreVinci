import { execute, completeSilent, TransportError } from './transport.js';

export const UpstreamError = TransportError;
export const executeWithContinuity = (body) => execute(body).then((response) => ({ response }));
export { completeSilent };
