// Original pixel landscape. Draw once at native resolution, then scale with CSS.
(() => {
  const canvas = document.getElementById("sky");
  const ctx = canvas.getContext("2d");
  let seed = 423;
  function random() {
    seed = (Math.imul(seed, 1664525) + 1013904223) >>> 0;
    return seed / 4294967296;
  }
  const pick = (a) => a[Math.floor(random() * a.length)];
  function rect(x, y, w, h, c) {
    ctx.fillStyle = c;
    ctx.fillRect(Math.floor(x), Math.floor(y), Math.ceil(w), Math.ceil(h));
  }
  // Integer scanlines keep the edges crisp even on high-density displays.
  function poly(c, ...p) {
    const ys = p.filter((_, i) => i % 2);
    for (let y = Math.min(...ys); y < Math.max(...ys); y++) {
      const cuts = [];
      for (let i = 0; i < p.length; i += 2) {
        const j = (i + 2) % p.length;
        if (y >= p[i + 1] !== y >= p[j + 1])
          cuts.push(Math.round(p[i] + ((y - p[i + 1]) * (p[j] - p[i])) / (p[j + 1] - p[i + 1])));
      }
      cuts.sort((a, b) => a - b);
      for (let i = 0; i < cuts.length; i += 2) rect(cuts[i], y, cuts[i + 1] - cuts[i], 1, c);
    }
  }
  function halo(x, y, size, color) {
    const gradient = ctx.createRadialGradient(x, y, 0, x, y, size);
    gradient.addColorStop(0, color);
    gradient.addColorStop(1, color.slice(0, 7) + "00");
    rect(x - size, y - size, 2 * size, 2 * size, gradient);
  }
  function star(x, y, size, c) {
    rect(x - size, y, 2 * size + 1, 1, c);
    rect(x, y - size, 1, 2 * size + 1, c);
    rect(x, y, 1, 1, "#fffdef");
  }
  const sky = ctx.createLinearGradient(0, 0, 0, 102);
  ["#19222e", "#384455", "#904438", "#ef5c2b", "#ffab43", "#ffde82"].forEach((c, i) =>
    sky.addColorStop(i / 5, c),
  );
  rect(0, 0, 480, 144, sky);
  halo(287, 85, 80, "#ff96347d");
  for (let i = 0; i < 190; i++) {
    const x = random() * 480,
      y = random() * 64;
    rect(x, y, 1, 1, pick(["#fdb588", "#fff6e5", "#ffe8bca0", "#f6bea0a4"]));
  }
  for (const [x, y] of [
    [216, 26],
    [250, 37],
    [311, 17],
    [336, 31],
    [401, 16],
    [455, 41],
    [181, 46],
  ]) {
    halo(x, y, 7, "#ffa34166");
    star(x, y, 2, "#ffecd2");
  }
  for (const [x, y, w, h] of [
    [234, 54, 51, 7],
    [276, 67, 40, 4],
    [318, 50, 34, 4],
    [406, 33, 57, 6],
    [448, 23, 44, 6],
    [303, 74, 52, 3],
    [363, 63, 62, 8],
    [144, 36, 57, 6],
  ]) {
    for (let j = 0; j < 13; j++) {
      const a = Math.round(random() * w);
      const b = Math.round((1 - Math.abs(a / w - 0.5) * 2) * h * random()) + 1;
      rect(x + a - 9, y - b, 10 + random() * 13, b, y < 42 ? "#c5633999" : "#ffaa55");
    }
    rect(x - 3, y, w + 6, 1, "#ffd48d");
    rect(x - 8, y + 2, w * 0.55, 1, "#ffc76b9c");
    rect(x + w * 0.85, y + 3, w * 0.42, 1, "#ffc76b95");
  }
  // Sun, far ridges and lake.
  halo(286, 83, 46, "#ffac70eb");
  for (let y = -14; y <= 14; y++) {
    const r = Math.round(Math.sqrt(206 - y * y));
    if (y !== 3 && y !== 8) rect(286 - r, y + 83, r * 2, 1, y < 0 ? "#fff3c4" : "#ffd895");
  }
  function ridge(c, points, jitter) {
    let drift = 0;
    for (let i = 2; i < points.length; i += 2) {
      const [x0, y0, x1, y1] = points.slice(i - 2, i + 2);
      for (let x = x0; x < x1; x++) {
        drift = drift * 0.76 + (random() - 0.5) * jitter;
        const y = Math.round(y0 + drift + ((y1 - y0) * (x - x0)) / (x1 - x0));
        rect(x, y, 1, 144 - y, c);
      }
    }
  }
  ridge("#da7d40", [0, 74, 228, 72, 274, 100, 290, 94, 321, 79, 331, 82, 375, 53, 480, 72], 2);
  ridge(
    "#c66c40",
    [
      0, 65, 195, 62, 218, 75, 231, 65, 266, 93, 291, 101, 316, 91, 350, 68, 365, 75, 418, 42, 465, 74, 480,
      64,
    ],
    2.4,
  );
  ridge(
    "#9e5233",
    [0, 70, 215, 54, 253, 90, 283, 106, 316, 97, 349, 83, 373, 87, 422, 49, 431, 58, 439, 55, 480, 89],
    2.4,
  );
  poly("#dd7644", 379, 83, 422, 49, 419, 55, 423, 55, 401, 70, 408, 62);
  poly("#ffcb87", 398, 68, 422, 49, 431, 59, 422, 55, 419, 59, 419, 55, 407, 65, 409, 61);
  ridge(
    "#804332",
    [
      0, 53, 186, 48, 218, 71, 232, 74, 257, 97, 284, 109, 307, 106, 334, 99, 379, 94, 445, 65, 459, 73, 480,
      51,
    ],
    1.8,
  );
  rect(200, 106, 140, 32, "#e78f53");
  for (let i = 0; i < 110; i++) {
    const y = random() * 28;
    rect(279 + random() * 32 - y * 0.7, 106 + y, random() * 10, 1, pick(["#ffb49e", "#ffdbad", "#a35428"]));
  }
  function pine(x, y, h, c) {
    rect(x, y - h, 1, h, c);
    for (let i = 2; i < h * 0.89; i++) {
      const w = Math.round(i * 0.23 * (0.56 + (i % 5) * 0.1 + random() * 0.34));
      rect(x - w, y - h + i, w * 2 + 1, 1, c);
      if (i % 4 === 0) rect(x - w - 1, y - h + i + 1, w * 2 + 3, 1, c);
    }
  }
  for (let i = 0; i < 2; i++) {
    const c = i ? "#2a292c" : "#583631";
    for (let x = 0; x < 480; x++) {
      const y = Math.floor(114 + i * 11 - Math.min(45, Math.abs(x - 286) * 0.48) + Math.sin(x * 0.082) * 4);
      rect(x, y, 1, 144 - y, c);
      if (random() > 0.48) pine(x, y + 3, Math.floor(3 + random() * (i ? 17 : 8)), c);
    }
  }
  for (const [x, h] of [
    [201, 45],
    [231, 30],
    [315, 29],
    [407, 48],
    [427, 64],
    [440, 46],
    [465, 85],
    [474, 78],
  ])
    pine(x, 102, h, "#202126");
  for (const [x, h] of [
    [218, 38],
    [247, 25],
    [423, 39],
    [451, 56],
    [461, 37],
  ])
    pine(x, 112, h, "#16181c");
  // Overlook and flowers.
  const ground = (x) =>
    Math.round(
      x < 303
        ? 136 + (x - 303) * 0.24
        : x < 322
          ? 124 - (x - 303) * 0.4
          : 113 + Math.sin(x * 0.05) * 2 + Math.cos(x * 0.13) * 2,
    );
  for (let x = 0; x < 480; x++) {
    const y = ground(x);
    rect(x, y, 1, 144 - y, "#181614");
    rect(x, y, 1, 4 + random() * 6, "#49312a");
    rect(x, y, 1, random() * 4 + 1, "#9e502f");
    if (random() > 0.3) rect(x, y - random() * 4, 1, 5, pick(["#a35438", "#c37440", "#e48d48"]));
    if (x > 304 && x < 395) rect(x, y, 1, random() * 2 + 1, "#ffb260");
  }
  for (let i = 0; i < 650; i++) {
    const x = random() * 480,
      y = ground(x) + random() * 22;
    rect(x, y, 1 + random() * 4, 1, pick(["#241e19", "#322521", "#5a3629", "#aa5430"]));
  }
  for (let i = 0; i < 145; i++) {
    const x = random() * 480,
      y = ground(x) + random() * 16;
    if (x > 336 && x < 392) continue;
    rect(x, y - 5, 1, 5, "#985536");
    rect(x - 1, y - 6, 2, 2, pick(["#ffdb83", "#eb7143", "#f97348", "#ffc26b", "#f5ac58"]));
  }
  for (let i = 0; i < 36; i++) {
    const x = 230 + random() * 245,
      y = 61 + random() * 64;
    if (Math.hypot(x - 286, y - 83) < 17) continue;
    halo(x, y, 4, "#ffb75c5c");
    rect(x, y, 1, 1, "#ffe8a6");
  }
  // Pack alpaca. Dark silhouettes first, warm edge light on the left.
  const ink = "#29201c",
    w = "#fff6d9",
    shade = "#d1af92",
    mid = "#f4debd",
    snow = "#fffdf0",
    woolShadow = "#a87b64";
  function draw(x, y, width, height, c) {
    rect(331 + x, 35 + y, width, height, c);
  }
  function shape(c, ...coords) {
    poly(c, ...coords.map((a, i) => (i % 2 ? 35 + a : 331 + a)));
  }
  function box(x, y, width, height, c, edge = ink) {
    draw(x + 2, y, width - 4, height, edge);
    draw(x, y + 2, width, height - 4, edge);
    draw(x + 1, y + 1, width - 2, height - 2, edge);
    draw(x + 2, y + 2, width - 4, height - 4, c);
  }
  draw(9, 77, 57, 3, "#241d19");
  draw(14, 80, 46, 1, "#452b22");
  // Legs, hooves and tail.
  for (const [x, y, c] of [
    [27, 60, woolShadow],
    [51, 60, woolShadow],
    [17, 61, mid],
    [43, 61, mid],
  ]) {
    box(x, y, 10, 19, c);
    draw(x + 2, y + 13, 7, 3, ink);
    draw(x + 2, y + 15, 6, 2, "#885444");
    if (c === mid) draw(x + 2, y + 5, 2, 8, snow);
  }
  box(55, 44, 11, 12, shade);
  box(58, 41, 10, 10, w);
  draw(60, 47, 4, 5, w);
  box(14, 40, 47, 26, shade);
  box(17, 36, 40, 32, mid);
  draw(16, 42, 43, 20, mid);
  draw(19, 56, 37, 9, w);
  draw(32, 63, 18, 3, shade);
  draw(55, 46, 4, 16, shade);
  draw(18, 65, 8, 2, w);
  for (const [x, y] of [
    [14, 57],
    [18, 62],
    [23, 62],
    [50, 61],
    [55, 57],
    [12, 49],
    [11, 43],
  ]) {
    box(x, y, 8, 7, w);
    draw(x + 1, y, 8, 4, w);
  }
  box(11, 24, 21, 31, w);
  draw(13, 44, 19, 12, w);
  draw(27, 34, 5, 20, shade);
  draw(12, 47, 4, 7, snow);
  draw(14, 53, 6, 8, snow);
  draw(23, 51, 5, 4, mid);
  draw(27, 54, 5, 4, mid);
  draw(46, 60, 6, 3, mid);
  // Canvas pack and computing modules.
  box(31, 34, 26, 26, "#d47847");
  draw(34, 37, 21, 20, "#9d492c");
  draw(35, 58, 20, 1, "#ffba5c");
  draw(37, 60, 2, 2, "#ef9c5e");
  draw(52, 60, 2, 2, "#ef9c5e");
  draw(54, 17, 2, 19, ink);
  draw(54, 19, 1, 14, "#a4abb1");
  draw(53, 16, 4, 4, ink);
  draw(54, 17, 2, 2, "#ffd172");
  for (const y of [27, 36, 45]) {
    box(33, y, 26, 11, "#434951");
    draw(35, y + 2, 22, 2, "#a2b5c1");
    draw(35, y + 4, 2, 4, "#72828c");
    draw(38, y + 5, 17, 3, "#16191d");
    draw(40, y + 5, 3, 2, "#ffa44e");
    draw(45, y + 5, 2, 2, "#abdaff");
    draw(52, y + 5, 2, 2, "#faf0dc");
  }
  // Windblown scarf.
  shape(ink, 10, 31, 3, 38, -7, 36, -13, 39, -8, 41, -11, 46, 0, 45, 9, 47, 18, 38);
  shape("#ff693e", 10, 33, 3, 40, -7, 38, -9, 39, -6, 41, -8, 44, 1, 43, 8, 45, 16, 37);
  box(7, 31, 26, 11, "#c3354c");
  draw(9, 33, 22, 5, "#ff6f42");
  draw(11, 33, 17, 2, "#ffb85d");
  box(8, 37, 8, 13, "#ec4b37");
  draw(10, 39, 3, 6, "#ff9644");
  draw(10, 46, 4, 1, "#ffdc77");
  // Ears and wool.
  shape(ink, 7, 18, 4, 10, 4, 2, 7, 2, 12, 6, 16, 14);
  shape(w, 8, 16, 6, 10, 6, 4, 10, 7, 13, 15);
  draw(8, 8, 2, 6, "#ffae86");
  shape(ink, 22, 13, 28, 3, 32, 1, 34, 1, 33, 11, 29, 18);
  shape(w, 24, 13, 29, 5, 32, 4, 31, 11, 28, 16);
  draw(28, 8, 2, 6, "#ffac92");
  box(4, 13, 29, 21, shade);
  box(2, 18, 29, 15, w);
  for (const [x, y] of [
    [4, 12],
    [8, 9],
    [14, 8],
    [20, 9],
    [25, 11],
    [28, 15],
    [28, 21],
    [26, 26],
  ])
    box(x, y, 8, 8, x >= 26 ? shade : snow);
  draw(6, 14, 23, 16, w);
  draw(9, 11, 13, 7, snow);
  draw(14, 10, 10, 6, snow);
  draw(24, 13, 4, 6, snow);
  draw(28, 16, 3, 13, mid);
  draw(27, 24, 5, 6, shade);
  draw(24, 29, 6, 3, shade);
  draw(3, 16, 7, 10, w);
  draw(5, 21, 18, 10, w);
  draw(6, 14, 10, 3, snow);
  draw(9, 16, 3, 2, mid);
  draw(19, 14, 4, 2, mid);
  draw(22, 16, 4, 2, mid);
  box(-2, 23, 16, 10, "#ffd2ab");
  draw(4, 22, 11, 9, w);
  draw(0, 25, 11, 5, "#ffdbb6");
  draw(14, 31, 10, 1, mid);
  draw(25, 20, 3, 6, mid);
  draw(3, 25, 4, 2, ink);
  draw(5, 27, 1, 2, ink);
  draw(6, 29, 3, 1, ink);
  draw(9, 28, 1, 1, ink);
  draw(15, 20, 5, 6, ink);
  draw(15, 19, 4, 2, ink);
  draw(16, 20, 2, 2, snow);
  draw(2, 21, 3, 3, ink);
  draw(2, 21, 1, 1, snow);
  draw(20, 26, 5, 2, "#ffab91");
  for (const [x, y] of [
    [325, 54],
    [387, 42],
    [402, 85],
    [310, 102],
  ])
    star(x, y, 2, "#ffe090");
  // Preserve contrast for the copy and dissolve the lower edge into the page.
  const fade = ctx.createLinearGradient(100, 0, 318, 0);
  fade.addColorStop(0, "#161615");
  fade.addColorStop(0.45, "#161615ef");
  fade.addColorStop(0.80, "#16161544");
  fade.addColorStop(0.86, "#16161500");
  fade.addColorStop(1, "#16161500");
  rect(0, 0, 480, 144, fade);
  const floor = ctx.createLinearGradient(0, 119, 0, 144);
  floor.addColorStop(0, "#16161500");
  floor.addColorStop(1, "#161615");
  rect(0, 119, 480, 25, floor);
})();

// Palette-mapped project sprites. The same artwork appears at all resolutions.
const sprites = {
  scope: [
    "#f5bf78",
    `
...........pp...
..........pwwp..
........ppwvhpp.
.......pwwpvhpp.
.....ppwwahhvpp.
....pwwppvvhhp..
...pppwhhvhhp...
..pwwpvvhhpp....
.ppavvhhpp....a.
phhvhppp........
.phhp.ee....a...
.....ewwe.......
....ew..we......
...ee....ee.....
..eh......he....
`,
  ],
  map: [
    "#aacde5",
    `
......ooo.......
.....oyyro......
....oywwwro..g..
..ggoywwwro.gwg.
.gwgoyyyrrggwwg.
gwwggoyrrgggwbg.
gwwbg.orrgggwbg.
gwbggg.orgbgwwg.
gwbggggwwgbgwwg.
ggwbgwwwwgbgwwg.
ggwggbbbggbgwgg.
gggggwwwwgbggg..
gg..ggwwwggg....
.....ggggg......
`,
  ],
  terminal: [
    "#ffa683",
    `
.oooooooooooooo.
oyyyyyyyyyyyyyyo
oywwwwwwwwwwwyro
oyhhhhhhhhhhhvro
oyhghhhhhhhhhvro
oyhhghhhhhhhhvro
oyhhhghhhhhhhvro
oyhhghhhggghhvro
oyhghhhhhhhhhvro
oyhhhhhhhhhhhvro
orooooooooooorro
.rrrrrrrrrrrrrr.
......eeeh......
...eeeeeeehhh...
..ewwwwwwwweeh..
`,
  ],
  glass: [
    "#abd1ec",
    `
....bbbbbb......
..bbwwwwwbb.....
.bwwwwwccwb.....
.bwwccccccbb....
bwwccgggaccb....
bwccgcccgccb....
bwccgggggccb....
bbccgcccgccb....
.bccgggggcb.....
.bbcccccbbbe....
..bbbbbbbeeoe...
....hhh...eoye..
...........eoye.
............eoye
.............eoe
`,
  ],
  brain: [
    "#f69672",
    `
....ff....ff....
...fwwf..fwwf...
.ffwpppffpppwff.
fwpfpppfppppfpwf
fwppffpffpffpppf
.fwppppffpppppf.
fwfffppffppfffpf
fwppppffffpppppf
fwpffppffppffppf
.ffpffpffpffpff.
..fpppffffpppf..
...fff.hh.fff...
.......ee.......
.......gg.......
`,
  ],
  folder: [
    "#f5bf78",
    `
...wwwwwwwe.....
...wbbbbbwe.....
...wwwwwwwe.....
.oooooobbwe.....
oyyyyyyooooooo..
oyyyyyyyyyyyyo..
oyooooooooooooo.
oyyyyyyyyyyyyyo.
oyyywwwwyyyyyyo.
oyyyoooooyyyyyo.
oyyyyyyyyyyyyyo.
oyyyyyyyyyyyyoo.
oroooooooooooro.
.rrrrrrrrrrrrr..
`,
  ],
  pulse: [
    "#aacde5",
    `
..gggggggggggg..
.gwwwwwwwwwwwwg.
.gahhhhhhhhhhhg.
.gahhhgghhhhhhg.
.gahhhggghhhhhg.
.gggggghghhgggg.
.gahhhhhgggghhg.
.gahhhhhhghhhhg.
.gahhhhhhhhhhhg.
.gaaaaaaaaaaaag.
..gggggggggggg..
......ggee......
.....aggeea.....
...aaaaeeeeee...
`,
  ],
  camera: [
    "#f4bf7f",
    `
.....ppppp......
....pwwwwpp.ppp.
.ppppwwwwpppppp.
pwwwwwwwwwwwwwpp
ppppppaaaaapggpp
pvvvappppppavvhp
pvvaaphhhhpavvhp
pvvapbhwwhhpavhp
pvvapbhwhhhpavhp
pvvapbhhhhvpavhp
pvvvaapppppavvhp
pvvvvvaaaaavvvhp
.pppppppppppppp.
`,
  ],
  robot: [
    "#ffa683",
    `
.......oo.......
.......yy.......
.......ee.......
...rrrrrrrrrr...
..owwwwwwwwwwo..
..owhhhhhhhhvo..
eeowhgghhgghvoee
eeowhgghhgghvoee
eeowhhhhhhhhvoee
..owhhhhhhhhvo..
..owwwwwwwwwvo..
...rrrrrrrrrr...
......eeee......
...eeewwwweee...
..oeewwwwwweeo..
`,
  ],
  chat: [
    "#abd1ec",
    `
..bbbbbbbb......
.bwwwwwwwbb.....
bwbcccccbbb.....
bwcccccccbb.....
bwccccgggggggg..
bwcccgwwwwwwwwg.
bbcccggggggggagg
.bbbbggggggggagg
.bbb.gwwgwwgwwgg
.bb..ggggggggagg
.....ggggggggagg
......aaaaaaaaa.
...........aaa..
............aa..
`,
  ],
  flask: [
    "#f5bf78",
    `
....wwwwwww.....
.....eweee......
.....eweee......
.....eweee...p..
.....eweee......
....eweehee.....
....ewgggge.....
...ewgggggge....
..ewgwwgggaae...
..ewggggggaae...
.ewggggwwggaae..
.ewggggggggaae..
.eaaaaaaaaaaae..
..eeeeeeeeeee...
`,
  ],
  letter: [
    "#ffa683",
    `
.....fffff......
....fwwwwwf.....
...fwwpppwwf....
..ffwwwwwwwff...
.ffwwpppppwwff..
fwfwwwwwwwwwwff.
fppfwpppppwwfpf.
fpwpfwwwwwwfpwf.
fpwwpfwwwwfpwwf.
fpwwwpffffpwwwf.
fpwwpfppppfpwwf.
fpwpfpwwwwpfpwf.
fppfpwwwwwwpfpf.
.fffffffffffff..
`,
  ],
};
function pixelArt(name) {
  const [, source] = sprites[name];
  const palette = {
    o: "#ff9648",
    y: "#ffdb72",
    r: "#ce5948",
    b: "#f78847",
    c: "#874128",
    w: "#fff9df",
    p: "#fdb351",
    v: "#a2442a",
    h: "#1f2328",
    e: "#c5c8c6",
    g: "#9ad1f3",
    a: "#507497",
    f: "#f7835d",
  };
  const canvas = document.createElement("canvas");
  canvas.width = canvas.height = 18;
  canvas.setAttribute("aria-hidden", "true");
  const pen = canvas.getContext("2d");
  source
    .trim()
    .split("\n")
    .forEach((row, y) =>
      [...row].forEach((c, x) => {
        if (palette[c]) {
          pen.fillStyle = palette[c];
          pen.fillRect(x + 1, y + 2, 1, 1);
        }
      }),
    );
  return canvas;
}
