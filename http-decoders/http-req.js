// Decoder: HTTP Request Forwarder
// Description: Forward HTTP request data and return the response body

/**
 * @param {Object} request
 * @param {Object} response
 * @param {number} [mode] - Optional mode parameter (0 for request, 1 for response)
 * @returns {Promise<string>}
 */
async function decode(request, response, mode) {
  const url = request.url || (request.headers && request.headers.Host ? `http://${request.headers.Host}${request.url || '/'}` : null);
  const method = request.method || "GET";
  if (!url) throw new Error("No URL available to replay request");

  try {
    const headers = {};
    for (const [k, v] of Object.entries(request.headers || {})) {
      if (!["host", "content-length", "transfer-encoding"].includes(k.toLowerCase()) && v) {
        headers[k] = String(v);
      }
    }
    const init = { method, headers };
    if (request.body && method !== "GET" && method !== "HEAD") {
      init.body = request.body;
    }
    const res = await fetch(url, init);
    const text = await res.text();
    try { return JSON.stringify(JSON.parse(text), null, 2); } catch (_) {}
    return text;
  } catch (e) {
    throw new Error(`HTTP request failed: ${e.message}`);
  }
}
