// Decoder: JSON Pretty Printer
// Description: Format JSON request/response body with indentation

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
    const obj = JSON.parse(body);
    return JSON.stringify(obj, null, 2);
  } catch (e) {
    throw new Error(`JSON parse failed: ${e.message}`);
  }
}
