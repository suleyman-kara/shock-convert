// Export the shared vector mark at native Windows sizes, without resampling.
import { Resvg } from "@resvg/resvg-js";
import { readFileSync, writeFileSync } from "node:fs";

const path = name => new URL(name, import.meta.url);
const source = readFileSync(path("../assets/icon.svg"));
const png = width => new Resvg(source, { fitTo: { mode: "width", value: width } }).render().asPng();
const sizes = [16, 20, 24, 32, 40, 48, 64, 96, 128, 256];
const header = Buffer.alloc(6 + sizes.length * 16);
header.writeUInt16LE(1, 2);
header.writeUInt16LE(sizes.length, 4);
let offset = header.length;
const images = sizes.map((size, i) => {
  const image = png(size);
  const entry = 6 + i * 16;
  header[entry] = header[entry + 1] = size % 256;
  header.writeUInt16LE(1, entry + 4);
  header.writeUInt16LE(32, entry + 6);
  header.writeUInt32LE(image.length, entry + 8);
  header.writeUInt32LE(offset, entry + 12);
  offset += image.length;
  return image;
});
writeFileSync(path("../assets/icon.ico"), Buffer.concat([header, ...images]));
const large = png(512);
writeFileSync(path("../assets/icon.png"), large);
writeFileSync(path("public/icon.png"), large);
writeFileSync(path("public/icon.svg"), source);
