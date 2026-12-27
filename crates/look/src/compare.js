// (shot, reference) as base64 PNG: how much differs, where, and a picture of it.
async (shot, reference) => {
  const load = async (data) => {
    const bytes = Uint8Array.from(atob(data), (c) => c.charCodeAt(0));
    return createImageBitmap(new Blob([bytes], { type: "image/png" }));
  };
  const [a, b] = await Promise.all([load(shot), load(reference)]);
  const width = Math.max(a.width, b.width);
  const height = Math.max(a.height, b.height);
  const pixels = (image) => {
    const canvas = new OffscreenCanvas(width, height);
    const pen = canvas.getContext("2d");
    pen.drawImage(image, 0, 0);
    return pen.getImageData(0, 0, width, height);
  };
  const first = pixels(a);
  const second = pixels(b);
  const TILE = 32;
  const columns = Math.ceil(width / TILE);
  const tiles = new Uint16Array(columns * Math.ceil(height / TILE));
  const faint = new Uint16Array(tiles.length);
  const deltas = new Uint8Array(width * height);
  const tileOf = (x, y) => Math.floor(y / TILE) * columns + Math.floor(x / TILE);
  for (let y = 0, i = 0; y < height; y += 1) {
    for (let x = 0; x < width; x += 1, i += 4) {
      let delta = 0;
      for (let c = 0; c < 4; c += 1) delta = Math.max(delta, Math.abs(first.data[i + c] - second.data[i + c]));
      deltas[i / 4] = delta;
      if (delta > 2) faint[tileOf(x, y)] += 1;
    }
  }
  let changed = 0;
  for (let y = 0, i = 0; y < height; y += 1) {
    for (let x = 0; x < width; x += 1, i += 4) {
      const delta = deltas[i / 4];
      const tile = tileOf(x, y);
      // Antialiasing differs by a little everywhere text is; a little over a whole area is
      // a tint that came or went.
      if (delta > 24 || (delta > 2 && faint[tile] > (TILE * TILE) / 4)) {
        changed += 1;
        tiles[tile] += 1;
        first.data.set([255, 0, 255, 255], i);
      } else {
        for (let c = 0; c < 3; c += 1) first.data[i + c] = first.data[i + c] * 0.35 + 160;
      }
    }
  }
  const boxes = [];
  const seen = new Set();
  for (let start = 0; start < tiles.length; start += 1) {
    if (!tiles[start] || seen.has(start)) continue;
    const box = { left: columns, top: Infinity, right: 0, bottom: 0, pixels: 0 };
    const pending = [start];
    seen.add(start);
    while (pending.length) {
      const tile = pending.pop();
      const x = tile % columns;
      const y = Math.floor(tile / columns);
      box.left = Math.min(box.left, x);
      box.right = Math.max(box.right, x + 1);
      box.top = Math.min(box.top, y);
      box.bottom = Math.max(box.bottom, y + 1);
      box.pixels += tiles[tile];
      for (const [dx, dy] of [[1, 0], [-1, 0], [0, 1], [0, -1]]) {
        const next = (y + dy) * columns + x + dx;
        if (x + dx >= 0 && x + dx < columns && tiles[next] && !seen.has(next)) {
          seen.add(next);
          pending.push(next);
        }
      }
    }
    boxes.push(box);
  }
  boxes.sort((p, q) => q.pixels - p.pixels);
  const regions = boxes.slice(0, 8).map((box) => {
    const region = {
      x: box.left * TILE,
      y: box.top * TILE,
      width: Math.min(box.right * TILE, width) - box.left * TILE,
      height: Math.min(box.bottom * TILE, height) - box.top * TILE,
    };
    const x = region.x + region.width / 2;
    const y = region.y + region.height / 2;
    scrollTo(0, Math.max(0, y - innerHeight / 2));
    const element = document.elementFromPoint(x - scrollX, y - scrollY);
    region.selector = element ? window.__look.where(element).selector : null;
    return region;
  });
  scrollTo(0, 0);
  const canvas = new OffscreenCanvas(width, height);
  canvas.getContext("2d").putImageData(first, 0, 0);
  const blob = await canvas.convertToBlob({ type: "image/png" });
  const picture = await new Promise((done) => {
    const reader = new FileReader();
    reader.onload = () => done(reader.result.split(",")[1]);
    reader.readAsDataURL(blob);
  });
  return {
    percent: Math.round((changed / (width * height)) * 10000) / 100,
    size: [a.width, a.height],
    reference_size: [b.width, b.height],
    regions,
    picture,
  };
}
