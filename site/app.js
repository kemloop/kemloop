// Language switch and latest test release. Without JavaScript the page stays
// in English and its button opens the list of releases on GitHub.
'use strict';

const RELEASES = 'https://api.github.com/repos/kemloop/kemloop/releases?per_page=30';
const DOWNLOADS = 'https://github.com/kemloop/kemloop/releases/download/';

const button = document.getElementById('download');
const details = document.getElementById('details');
let strings = null;
let lang = 'en';
let release = { state: 'loading' };

// The newest published app release (tag app-v…) that carries an APK.
function pickRelease(list) {
  for (const item of list) {
    if (item.draft || !item.tag_name.startsWith('app-v')) continue;
    const apk = item.assets.find((a) => a.name.endsWith('.apk'));
    if (!apk || !apk.browser_download_url.startsWith(DOWNLOADS)) continue;
    const cert = /^Certificate SHA-256: ([0-9a-f]{64})\s*$/im.exec(item.body || '');
    return {
      state: 'ready',
      version: item.tag_name.slice('app-v'.length),
      url: apk.browser_download_url,
      size: Math.ceil(apk.size / 1e6),
      date: new Date(item.published_at),
      sha256: (apk.digest || '').replace(/^sha256:/, ''),
      cert: cert ? cert[1].toLowerCase() : '',
    };
  }
  return { state: 'none' };
}

function render() {
  if (!strings) return;
  document.documentElement.lang = lang;
  document.title = strings.title;
  for (const el of document.querySelectorAll('[data-i18n]')) {
    el.textContent = strings[el.dataset.i18n];
  }
  for (const el of document.querySelectorAll('[data-i18n-alt]')) {
    el.alt = strings[el.dataset.i18nAlt];
  }
  for (const el of document.querySelectorAll('[data-lang]')) {
    el.setAttribute('aria-pressed', String(el.dataset.lang === lang));
  }
  if (release.state === 'ready') {
    button.href = release.url;
    button.textContent = strings.download;
    details.textContent = strings.version
      .replace('{version}', release.version)
      .replace('{size}', release.size)
      .replace('{date}', release.date.toLocaleDateString(lang, { dateStyle: 'long' }));
    document.getElementById('sha256').textContent = release.sha256 || '—';
    document.getElementById('cert').textContent = release.cert || '—';
  } else if (release.state !== 'loading') {
    details.textContent = strings[release.state];
  }
}

async function setLanguage(next) {
  const response = await fetch(`locales/${next}.json`);
  if (!response.ok) return;
  strings = await response.json();
  lang = next;
  render();
}

async function loadRelease() {
  try {
    const response = await fetch(RELEASES, { headers: { Accept: 'application/vnd.github+json' } });
    if (!response.ok) throw new Error(`GitHub answered ${response.status}`);
    release = pickRelease(await response.json());
  } catch (error) {
    console.error(error);
    release = { state: 'failed' };
  }
  render();
}

for (const el of document.querySelectorAll('[data-lang]')) {
  el.addEventListener('click', () => {
    try { localStorage.setItem('lang', el.dataset.lang); } catch { /* storage is off */ }
    setLanguage(el.dataset.lang);
  });
}

let saved = null;
try { saved = localStorage.getItem('lang'); } catch { /* storage is off */ }
const preferred = navigator.language.startsWith('es') ? 'es' : 'en';
setLanguage(['en', 'es'].includes(saved) ? saved : preferred);
loadRelease();
