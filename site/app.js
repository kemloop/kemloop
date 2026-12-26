// Language switch, newest version of each app, and the copy button of contact
// links. Without JavaScript the pages stay in English and the download buttons
// open the list of releases on GitHub.
'use strict';

const RELEASES = 'https://api.github.com/repos/kemloop/kemloop/releases?per_page=30';
const DOWNLOADS = 'https://github.com/kemloop/kemloop/releases/download/';
const FILES = { android: '.apk', windows: '-windows.exe' };

const byId = (id) => document.getElementById(id);
let strings = null;
let lang = 'en';
let state = 'loading';
let apps = {};
let copied = false;

// For each system, the newest published app release (tag app-v…) with its file.
function pickApps(releases) {
  const found = {};
  for (const release of releases) {
    if (release.draft || !release.tag_name.startsWith('app-v')) continue;
    for (const [system, ending] of Object.entries(FILES)) {
      const file = release.assets.find((a) => a.name.endsWith(ending));
      if (found[system] || !file || !file.browser_download_url.startsWith(DOWNLOADS)) continue;
      found[system] = {
        version: release.tag_name.slice('app-v'.length),
        url: file.browser_download_url,
        megabytes: file.size / 2 ** 20,
        sha256: (file.digest || '').replace(/^sha256:/, ''),
      };
    }
  }
  return found;
}

function visitorSystem() {
  if (/android/i.test(navigator.userAgent)) return 'android';
  return 'windows';
}

function renderDownloads() {
  for (const system of Object.keys(FILES)) {
    const app = apps[system];
    byId(system).classList.toggle('main', system === visitorSystem());
    if (app) {
      byId(system).href = app.url;
      byId(`${system}-details`).textContent = strings.version
        .replace('{version}', app.version)
        .replace('{size}', app.megabytes.toLocaleString(lang, { maximumFractionDigits: 1 }));
      const sha256 = byId(`${system}-sha256`); // only on the front page
      if (sha256) sha256.textContent = app.sha256 || '—';
    }
  }
  const missing = state === 'ready' && Object.keys(FILES).some((system) => !apps[system]);
  byId('status').textContent = state === 'failed' ? strings.failed : missing ? strings.missing : '';
}

// Which kind of link opened this page.
const page = location.pathname.includes('/pay') ? 'pay' : 'add';

function render() {
  if (!strings) return;
  document.documentElement.lang = lang;
  for (const el of document.querySelectorAll('[data-i18n]')) el.textContent = strings[el.dataset.i18n];
  for (const el of document.querySelectorAll('[data-i18n-alt]')) el.alt = strings[el.dataset.i18nAlt];
  for (const el of document.querySelectorAll('[data-lang]')) {
    el.setAttribute('aria-pressed', String(el.dataset.lang === lang));
  }
  if (byId('status')) renderDownloads();
  if (byId('copied')) byId('copied').textContent = copied ? strings[`${page}_copied`] : '';
  document.dispatchEvent(new Event('texts')); // scan.js draws its part
}

async function setLanguage(next) {
  const response = await fetch(`locales/${next}.json`);
  if (!response.ok) return;
  strings = await response.json();
  lang = next;
  render();
}

async function loadReleases() {
  try {
    const response = await fetch(RELEASES, { headers: { Accept: 'application/vnd.github+json' } });
    if (!response.ok) throw new Error(`GitHub answered ${response.status}`);
    apps = pickApps(await response.json());
    state = 'ready';
  } catch (error) {
    console.error(error);
    state = 'failed';
  }
  render();
}

for (const el of document.querySelectorAll('[data-lang]')) {
  el.addEventListener('click', () => {
    try { localStorage.setItem('lang', el.dataset.lang); } catch { /* storage is off */ }
    setLanguage(el.dataset.lang);
  });
}
byId('copy')?.addEventListener('click', async () => {
  await navigator.clipboard.writeText(`https://kemloop.com/${page}${location.hash}`);
  copied = true;
  render();
});

let saved = null;
try { saved = localStorage.getItem('lang'); } catch { /* storage is off */ }
const preferred = navigator.language.startsWith('es') ? 'es' : 'en';
setLanguage(['en', 'es'].includes(saved) ? saved : preferred);
if (byId('status')) loadReleases();
