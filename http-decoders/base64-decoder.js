// Decoder: Base64 Decoder
// Description: Decode Base64-encoded HTTP request or response body

/**
 * @param {Object} request
 * @param {Object} response
 * @param {number} [mode] - Optional mode parameter (0 for request, 1 for response)
 * @returns {Promise<string>}
 */
async function decode(request, response, mode) {
  const body = response.body || request.body;
  if (!body) throw new Error("No body content to decode");
  try {
    const decoded = atob(body.trim());
    // Try to pretty-print if it looks like JSON
    try { return JSON.stringify(JSON.parse(decoded), null, 2); } catch (_) {}
    return decoded;
  } catch (e) {
    throw new Error(`Base64 decode failed: ${e.message}`);
  }
}
