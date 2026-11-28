const fs = require('node:fs');
const [input, output] = process.argv.slice(2);
const csv = fs.readFileSync(input, 'utf8').trim().split(/\r?\n/);
const columns = csv.shift().split(',');
const models = [
  { field: 'dense_1_3', name: 'Dense 1.3', color: '#096988', mark: 'circle' },
  { field: 'dense_1_3_PT_KD_3', name: 'Dense PT KD3', color: '#9c4c0e', mark: 'square' },
  { field: 'crossdock_default2018_KD_4', name: 'CrossDock KD4', color: '#267154', mark: 'triangle' },
];
const rows = csv.map(line => Object.fromEntries(line.split(',').map((v, i) => [columns[i], v])));
if (rows.length !== 9 || rows.some((row, i) => Number(row.rank) !== i + 1)) {
  throw new Error('Expected nine poses in documented rank order');
}
const left = 120, right = 546, top = 180, rowHeight = 41, bottom = 550;
const x = score => left + (right - left) * Number(score);
const txt = (x, y, s, opt = '') => '<text x="' + x + '" y="' + y + '" ' + opt + '>' + s + '</text>';
const line = (x1, y1, x2, y2, color, width = 1) =>
  '<line x1="' + x1 + '" y1="' + y1 + '" x2="' + x2 + '" y2="' + y2 + '" stroke="' + color + '" stroke-width="' + width + '"/>';
function marker(kind, cx, cy, fill, s = 6) {
  if (kind === 'circle') return '<circle cx="' + cx + '" cy="' + cy + '" r="' + s + '" fill="' + fill + '"/>';
  if (kind === 'square') return '<rect x="' + (cx-s) + '" y="' + (cy-s) + '" width="' + (s*2) + '" height="' + (s*2) + '" fill="' + fill + '"/>';
  if (kind === 'triangle') return '<polygon points="' + cx + ',' + (cy-s-2) + ' ' + (cx+s+1) + ',' + (cy+s) + ' ' + (cx-s-1) + ',' + (cy+s) + '" fill="' + fill + '"/>';
  return '<polygon points="' + cx + ',' + (cy-s) + ' ' + (cx+s) + ',' + cy + ' ' + cx + ',' + (cy+s) + ' ' + (cx-s) + ',' + cy + '" fill="' + fill + '" stroke="#fff" stroke-width="1.5"/>';
}
const out = [
  '<svg xmlns="http://www.w3.org/2000/svg" width="680" height="634" viewBox="0 0 680 634" role="img" aria-labelledby="title desc">',
  '<title id="title">5V8O pose scores by rank and CNN</title>',
  '<desc id="desc">Nine Alpha.3 Hop CPU poses. Rows follow ensemble rank. Colored shapes show each of the three CNN pose scores; the dark diamond marks their mean.</desc>',
  '<rect width="680" height="634" fill="#fff"/>',
  '<g font-family="Arial, sans-serif" fill="#17232d">',
  txt(34,49,'Nine poses, three CNNs','font-size="34" font-weight="700"'),
  txt(34,83,'5V8O / 8ZM · 1.0.0-alpha.3 · Hop CPU','font-size="22" fill="#425661"')
];
const legendXs = [45, 192, 375];
models.forEach((model, i) => {
  out.push(marker(model.mark, legendXs[i], 116, model.color));
  out.push(txt(legendXs[i] + 15, 123, model.name, 'font-size="19"'));
});
out.push(marker('diamond', 548, 116, '#17232d', 9));
out.push(txt(563,123,'Mean','font-size="19" font-weight="700"'));
out.push(txt(61,163,'Rank','text-anchor="middle" font-size="19" font-weight="700"'));
out.push(txt(602,163,'Mean','text-anchor="middle" font-size="19" font-weight="700"'));
out.push('<rect x="32" y="182" width="616" height="36" fill="#ebf3f6"/>');
for (const tick of [0,.25,.50,.75,1]) {
  out.push(line(x(tick),top,x(tick),bottom,'#cfdae0'));
  out.push(txt(x(tick),580,String(tick),'text-anchor="middle" font-size="19"'));
}
for (const row of rows) {
  const rank = Number(row.rank), y = 199 + (rank - 1) * rowHeight;
  out.push(line(32,y+20,648,y+20,'#e4ebee'));
  out.push(txt(61,y+7,row.rank,'text-anchor="middle" font-size="22" font-weight="700"'));
  for (const [index, model] of models.entries()) {
    out.push(marker(model.mark,x(row[model.field]),y+(index-1)*8,model.color));
  }
  out.push(marker('diamond',x(row.cnn_score),y,'#17232d',10));
  out.push(txt(602,y+7,Number(row.cnn_score).toFixed(3),'text-anchor="middle" font-size="20" font-weight="700"'));
}
out.push(line(left,bottom,right,bottom,'#344955',1.5));
out.push(txt(333,615,'CNN pose score','text-anchor="middle" font-size="23" font-weight="700"'));
out.push('</g></svg>');
fs.writeFileSync(output, out.join('\n') + '\n');
