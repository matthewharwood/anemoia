/** The static site uses normal relative paths. A portable HTML edition
 * carries exactly those bytes in inert script blocks. Resolve on demand
 * and release the encoded text so only the binary resource has to stay. */
const resolved = new Map<string, string>()
export function asset(path: string) {
  const url = resolved.get(path)
  if (url) return url
  const node = document.getElementById('asset:' + path)
  if (!node) return path
  const src = node.textContent!.trim()
  const fast = Uint8Array as typeof Uint8Array & { fromBase64?: (base64: string) => Uint8Array<ArrayBuffer> }
  let bytes: Uint8Array<ArrayBuffer>
  if (fast.fromBase64) bytes = fast.fromBase64(src)
  else {
    const text = atob(src)
    bytes = new Uint8Array(text.length)
    for (let i = 0; i < text.length; i++) bytes[i] = text.charCodeAt(i)
  }
  const object = URL.createObjectURL(new Blob([bytes], { type: node.getAttribute('type')! }))
  node.remove()
  resolved.set(path, object)
  return object
}
