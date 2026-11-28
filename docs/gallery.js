const catalog = JSON.parse(document.getElementById('catalog').textContent);
const cases = new Map(catalog.map(entry => [entry.id, entry]));
const frame = document.getElementById('scene-frame');
const list = document.getElementById('case-list');
const card = document.getElementById('pose-card');
const title = document.getElementById('case-title');
const ligand = document.getElementById('case-ligand');
const rmsd = document.getElementById('case-rmsd');
const pdb = document.getElementById('pdb-link');
const smallScreen = matchMedia('(max-width: 760px)');
let current = null;
const listing = new Map();

function rmsdLabel(entry) {
  return `${entry.rmsd_A.toFixed(3)} Å`;
}

for (const entry of catalog) {
  const item = document.createElement('li');
  const link = document.createElement('a');
  link.href = '#' + entry.id;
  link.setAttribute('aria-label', `${entry.name}, ${entry.id}, ${entry.family}, Top1 RMSD ${rmsdLabel(entry)}`);
  const identity = document.createElement('span');
  identity.className = 'case-identity';
  const name = document.createElement('span');
  name.className = 'case-name';
  name.textContent = entry.name;
  const component = document.createElement('span');
  component.className = 'case-component';
  component.textContent = [entry.family, entry.id].join(' · ');
  const score = document.createElement('span');
  score.className = 'case-score';
  score.textContent = rmsdLabel(entry);
  identity.append(name, component);
  link.append(identity, score);
  item.append(link);
  list.append(item);
  listing.set(entry.id, link);
  link.addEventListener('click', () => {
    if (smallScreen.matches) requestAnimationFrame(() => card.scrollIntoView({ block: 'start' }));
  });
}

function showCase(entry) {
  if (current === entry.id) return;
  listing.get(current)?.removeAttribute('aria-current');
  current = entry.id;
  card.dataset.case = current;
  listing.get(current).setAttribute('aria-current', 'true');
  title.textContent = entry.name;
  ligand.textContent = [current, entry.ligand, entry.family].join(' · ');
  rmsd.textContent = rmsdLabel(entry);
  pdb.href = 'https://www.rcsb.org/structure/' + current;
  frame.style.removeProperty('height');
  frame.src = 'viewer.html?case=' + encodeURIComponent(current) + '&v=diverse-20';
}

window.addEventListener('message', event => {
  if (event.origin !== location.origin || event.source !== frame.contentWindow) return;
  const data = event.data;
  if (data?.type !== 'kite-viewer-size' || data.case !== current) return;
  if (!Number.isInteger(data.height) || data.height < 260 || data.height > 2400) return;
  frame.style.height = data.height + 'px';
});

function selectFromHash() {
  const hash = location.hash.slice(1);
  if (hash === 'example-list' && current) return;
  showCase(cases.get(hash.toUpperCase()) || cases.get('8A9O') || catalog[0]);
}

addEventListener('hashchange', selectFromHash);
selectFromHash();
