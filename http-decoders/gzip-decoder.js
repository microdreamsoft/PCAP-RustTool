// Decoder: Gzip Decoder
// Description: Decompress Gzip-encoded HTTP request or response body

/**
 * @param {Object} request
 * @param {Object} response
 * @param {number} [mode] - Optional mode parameter (0 for request, 1 for response)
 * @returns {Promise<string>}
 */
async function decode(request, response, mode) {
  const body = response.body || request.body;
  if (!body) throw new Error("No body content to decode");

  // Convert the display string back to bytes, then gunzip
  try {
    const bytes = Uint8Array.from(body, c => c.charCodeAt(0));
    const ds = new DecompressionStream("gzip");
    const writer = ds.writable.getWriter();
    writer.write(bytes);
    writer.close();
    const reader = ds.readable.getReader();
    const chunks = [];
    while (true) {
      const { done, value } = await reader.read();
      if (done) break;
      chunks.push(value);
    }
    const totalLen = chunks.reduce((s, c) => s + c.length, 0);
    const result = new Uint8Array(totalLen);
    let offset = 0;
    for (const c of chunks) { result.set(c, offset); offset += c.length; }
    const text = new TextDecoder("utf-8").decode(result);
    try { return JSON.stringify(JSON.parse(text), null, 2); } catch (_) {}
    return text;
  } catch (e) {
    throw new Error(`Gzip decode failed: ${e.message}`);
  }
}
