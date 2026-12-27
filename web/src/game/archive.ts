// The baked light probes are correlated horizontally. Store each colour plane
// as byte differences before gzip. Undo modulo 256, including alpha and HDR LUTs.
export function restore(data: Uint8Array) {
  if (data.length % 4) throw Error('Truncated RGBA field')
  const samples = data.length / 4
  const bytes = new Uint8Array(data.length)
  for (let c = 0; c < 4; c++) {
    let v = 0
    for (let i = 0; i < samples; i++) {
      v = (v + data[c * samples + i]) & 255
      bytes[4 * i + c] = v
    }
  }
  return bytes
}
