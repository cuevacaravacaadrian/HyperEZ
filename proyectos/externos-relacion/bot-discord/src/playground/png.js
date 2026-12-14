import zlib from "node:zlib";

const TABLA = (() => {
  const t = new Uint32Array(256);
  for (let n = 0; n < 256; n++) {
    let c = n;
    for (let k = 0; k < 8; k++) c = c & 1 ? 0xedb88320 ^ (c >>> 1) : c >>> 1;
    t[n] = c >>> 0;
  }
  return t;
})();

function crc32(datos) {
  let c = 0xffffffff;
  for (const b of datos) c = TABLA[(c ^ b) & 0xff] ^ (c >>> 8);
  return (c ^ 0xffffffff) >>> 0;
}

function trozo(tipo, datos) {
  const largo = Buffer.alloc(4);
  largo.writeUInt32BE(datos.length);
  const cuerpo = Buffer.concat([Buffer.from(tipo, "ascii"), datos]);
  const crc = Buffer.alloc(4);
  crc.writeUInt32BE(crc32(cuerpo));
  return Buffer.concat([largo, cuerpo, crc]);
}

export function leerBmp(buffer) {
  if (buffer.length < 54 || buffer[0] !== 0x42 || buffer[1] !== 0x4d) throw new Error("no es un BMP");
  const inicio = buffer.readUInt32LE(10);
  const ancho = buffer.readInt32LE(18);
  const altoFirmado = buffer.readInt32LE(22);
  const bits = buffer.readUInt16LE(28);
  const compresion = buffer.readUInt32LE(30);
  if (compresion !== 0 || (bits !== 24 && bits !== 32)) throw new Error("formato BMP no admitido");
  const alto = Math.abs(altoFirmado);
  if (ancho <= 0 || alto <= 0 || ancho > 4096 || alto > 4096) throw new Error("tamaño no admitido");
  const bpp = bits / 8;
  const fila = Math.ceil((ancho * bpp) / 4) * 4;
  if (buffer.length < inicio + fila * alto) throw new Error("BMP incompleto");
  const rgb = Buffer.alloc(ancho * alto * 3);
  for (let y = 0; y < alto; y++) {
    const origen = inicio + (altoFirmado > 0 ? alto - 1 - y : y) * fila;
    for (let x = 0; x < ancho; x++) {
      const o = origen + x * bpp;
      const d = (y * ancho + x) * 3;
      rgb[d] = buffer[o + 2];
      rgb[d + 1] = buffer[o + 1];
      rgb[d + 2] = buffer[o];
    }
  }
  return { ancho, alto, rgb };
}

export function escribirPng({ ancho, alto, rgb }) {
  const crudo = Buffer.alloc((ancho * 3 + 1) * alto);
  for (let y = 0; y < alto; y++) {
    crudo[y * (ancho * 3 + 1)] = 0;
    rgb.copy(crudo, y * (ancho * 3 + 1) + 1, y * ancho * 3, (y + 1) * ancho * 3);
  }
  const cabecera = Buffer.alloc(13);
  cabecera.writeUInt32BE(ancho, 0);
  cabecera.writeUInt32BE(alto, 4);
  cabecera[8] = 8;
  cabecera[9] = 2;
  return Buffer.concat([
    Buffer.from([0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a]),
    trozo("IHDR", cabecera),
    trozo("IDAT", zlib.deflateSync(crudo, { level: 9 })),
    trozo("IEND", Buffer.alloc(0)),
  ]);
}

export function bmpAPng(buffer) {
  return escribirPng(leerBmp(buffer));
}
