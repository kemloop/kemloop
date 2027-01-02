// The network explorer. The chain part comes from a summary that a scheduled
// task of the repository keeps in its branch scan-data (crates/scan): the page
// never talks to a node. The app part comes from GitHub too. A search stays in
// the browser, after the # of the address, so no server learns what a visitor
// looks for.
'use strict';

const DATA = 'https://raw.githubusercontent.com/kemloop/kemloop/scan-data/scan-data.json';
const REPOSITORY = 'https://api.github.com/repos/kemloop/kemloop';
const REFRESH = 5 * 60_000; // GitHub keeps a copy of the file for this long
const LATE = 2 * 3600_000; // the task runs every 15 minutes, when GitHub has room
const SHOWN = 25;

let chain = null;
let chainFailed = false;
let app = null;
let appFailed = false;

const number = (value) => value.toLocaleString(lang);
const when = (time) => new Date(time).toLocaleString(lang, { dateStyle: 'medium', timeStyle: 'medium' });
const fill = (text, values) => text.replace(/\{(\w+)\}/g, (_, name) => values[name]);
const short = (address) => `${address.slice(0, 10)}…${address.slice(-6)}`;

// Everything from the file goes in as text, never as HTML.
function make(tag, className, ...children) {
  const el = document.createElement(tag);
  if (className) el.className = className;
  el.append(...children);
  return el;
}

// Amounts are whole numbers of utkem; 1 TKEM is 10^6. They can be larger than
// what a JavaScript number holds, so the point is placed in the text.
function money({ amount }) {
  const digits = amount.padStart(7, '0');
  const decimals = digits.slice(-6).replace(/0+$/, '');
  const point = (1.5).toLocaleString(lang).charAt(1);
  return `${BigInt(digits.slice(0, -6)).toLocaleString(lang)}${decimals && point + decimals} TKEM`;
}

function wallet(address) {
  const link = make('a', '', short(address));
  link.href = `#${address}`;
  link.title = address;
  return link;
}

function transactionRow(tx) {
  const hash = make('span', 'muted mono', `${tx.hash.slice(0, 10)}…`);
  hash.title = tx.hash;
  const label = make('b', '', tx.gift ? strings.scan_gift : strings.scan_payment);
  const row = make('li', '', make('div', 'what', label, make('span', 'muted', when(tx.time)), hash));
  const who = make('div', 'who');
  for (const payment of tx.payments) {
    who.append(make('div', '', wallet(payment.from), ' → ', wallet(payment.to), make('b', 'amount', money(payment))));
  }
  row.append(who, tx.ok
    ? make('span', 'state icon on', strings.scan_ok)
    : make('span', 'state icon failed', strings.scan_bad));
  return row;
}

function renderTransactions() {
  const wanted = byId('search').value.trim().toLowerCase();
  const all = chain.transactions;
  const found = all.filter((tx) => !wanted || tx.hash.toLowerCase() === wanted
    || tx.payments.some((p) => p.from === wanted || p.to === wanted));
  byId('transactions').replaceChildren(...found.slice(0, SHOWN).map(transactionRow));
  let note = '';
  if (!all.length) note = strings.scan_empty;
  else if (!found.length) note = fill(strings.scan_nothing, { count: number(all.length) });
  else if (found.length > SHOWN) note = fill(strings.scan_more, { shown: SHOWN, count: number(found.length) });
  byId('more').textContent = note;
}

function renderChain() {
  byId('chain-none').hidden = Boolean(chain) || chainFailed;
  byId('chain-error').hidden = !chainFailed;
  byId('chain-error').textContent = strings.scan_error;
  byId('chain').hidden = !chain;
  if (!chain) return;
  const late = Date.now() - chain.time > LATE;
  byId('chain-state').className = `icon ${late ? 'late' : 'on'}`;
  byId('chain-state').textContent = fill(late ? strings.scan_late : strings.scan_on, { time: when(chain.time) });
  const all = chain.transactions;
  byId('total').textContent = number(all.length);
  byId('failed').textContent = number(all.filter((tx) => !tx.ok).length);
  byId('height').textContent = number(chain.height);
  byId('nodes').textContent = number(chain.nodes);
  renderTransactions();
}

function renderApp() {
  if (app) for (const [id, value] of Object.entries(app)) byId(id).textContent = number(value);
  byId('app-error').textContent = appFailed ? strings.scan_no_github : '';
}

function renderScan() {
  if (!strings) return;
  renderChain();
  renderApp();
}

async function loadChain() {
  try {
    const response = await fetch(DATA, { cache: 'no-cache' });
    chainFailed = !response.ok && response.status !== 404;
    chain = response.ok ? await response.json() : null;
  } catch (error) {
    console.error(error);
    chainFailed = true;
    chain = null;
  }
  renderScan();
}

async function github(path) {
  const response = await fetch(`${REPOSITORY}/${path}`, { headers: { Accept: 'application/vnd.github+json' } });
  if (!response.ok) throw new Error(`GitHub answered ${response.status}`);
  return response.json();
}

async function loadApp() {
  try {
    const [releases, issues] = await Promise.all([
      github('releases?per_page=100'),
      github('issues?labels=bug&state=all&per_page=100'),
    ]);
    const files = releases.filter((r) => !r.draft && r.tag_name.startsWith('app-v')).flatMap((r) => r.assets)
      .filter((a) => Object.values(FILES).some((ending) => a.name.endsWith(ending)));
    const reports = issues.filter((issue) => !issue.pull_request);
    app = {
      downloads: files.reduce((sum, file) => sum + file.download_count, 0),
      open: reports.filter((issue) => issue.state === 'open').length,
      solved: reports.filter((issue) => issue.state === 'closed').length,
    };
  } catch (error) {
    console.error(error);
    appFailed = true;
  }
  renderScan();
}

function searchFromAddress() {
  byId('search').value = decodeURIComponent(location.hash.slice(1));
  if (chain && strings) renderTransactions();
}

document.addEventListener('texts', renderScan);
window.addEventListener('hashchange', searchFromAddress);
byId('search').addEventListener('input', () => {
  history.replaceState(null, '', `${location.pathname}#${encodeURIComponent(byId('search').value.trim())}`);
  if (chain && strings) renderTransactions();
});
searchFromAddress();
loadChain();
loadApp();
setInterval(() => { if (chain && !document.hidden) loadChain(); }, REFRESH);
