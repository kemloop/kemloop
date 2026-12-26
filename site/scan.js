// The network explorer. The chain part comes from scan-data.json, a summary
// written next to a node by chain/scripts/scan.py: the page never talks to a
// node. Without that file there is no public chain, and the page says so. The
// app part comes from GitHub. A search stays in the browser, after the # of
// the address, so no server learns what a visitor looks for.
'use strict';

const DATA = 'scan-data.json';
const REPOSITORY = 'https://api.github.com/repos/kemloop/kemloop';
const REFRESH = 15_000;
const LATE = 10 * 60_000; // without blocks for this long, the chain has stopped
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
function money({ amount, denom }) {
  if (denom !== 'utkem') return `${amount} ${denom}`;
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
  const label = strings[`scan_${tx.kind}`] ?? strings.scan_other;
  const hash = make('span', 'muted mono', `${tx.hash.slice(0, 10)}… · ${fill(strings.scan_block, { height: number(tx.height) })}`);
  hash.title = tx.hash;
  const row = make('li', '', make('div', 'what', make('b', '', label), make('span', 'muted', when(tx.time)), hash));
  const who = make('div', 'who');
  for (const payment of tx.payments) {
    who.append(make('div', '', wallet(payment.from), ' → ', wallet(payment.to), make('b', 'amount', money(payment))));
  }
  row.append(who, tx.failure
    ? make('span', 'state icon failed', strings.scan_bad)
    : make('span', 'state icon on', strings.scan_ok));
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
  const late = Date.now() - new Date(chain.time) > LATE;
  byId('chain-state').className = `icon ${late ? 'late' : 'on'}`;
  byId('chain-state').textContent = fill(late ? strings.scan_late : strings.scan_on, { time: when(chain.time) });
  byId('total').textContent = number(chain.total);
  byId('failed').textContent = number(chain.failures.reduce((sum, failure) => sum + failure.count, 0));
  byId('height').textContent = number(chain.height);
  byId('validators').textContent = number(chain.validators);
  byId('counted').textContent = chain.counted < chain.total ? fill(strings.scan_counted, { count: number(chain.counted) }) : '';
  byId('failures').replaceChildren(...chain.failures.map(({ code, reason, count }) => make('li', '',
    make('span', '', reason || code, make('span', 'muted', code)), make('b', '', number(count)))));
  byId('failures').parentElement.hidden = !chain.failures.length;
  byId('blocks').replaceChildren(...chain.blocks.map(({ height, time, transactions }) => make('li', '',
    make('span', '', make('b', '', number(height)), make('span', 'muted', when(time))),
    make('span', '', fill(strings.scan_block_count, { count: number(transactions) })))));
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
