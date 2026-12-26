// Routes are relative to the suite manual. Each product owns its source,
// release sequence, issue tracker and Rust API reference.
const names = {
  suite: 'rsAirwindows',
  consolidated: 'rsAirwindowsConsolidated',
  meter: 'rsMeter',
};
export type Product = keyof typeof names;
export const products = Object.keys(names) as Product[];
export const labels = { suite: 'Plug-ins', consolidated: 'Consolidated', meter: 'Meter' };

export function product(key: Product) {
  const name = names[key];
  const prefix = key === 'suite' ? '' : key + '/';
  const base = import.meta.env.BASE_URL.replace(/\/$/, '') + '/';
  const repo = 'https://github.com/robhanlon22/' + name;
  return {
    key,
    name,
    repo,
    api: key === 'suite' ? base + 'api/' : 'https://robhanlon22.github.io/' + name + '/api/',
    source: (path: string) => repo + '/blob/main/' + path,
    url: (path = '') => base + prefix + path,
  };
}

// The same guide keys appear in the Pagefind index and the directory results.
export const guides = {
  'start/': 'Build and install individual plug-ins',
  'developers/': 'Plug-in development and validation',
  'rack/': 'Individual modules for VCV Rack, CV and routing',
  'consolidated/start/': 'Consolidated browser, WAV playback and setup',
  'consolidated/rack/': 'Consolidated for VCV Rack',
  'consolidated/developers/': 'Consolidated development and validation',
  'meter/': 'Read the sweep and compare Meter scores',
  'meter/rack/': 'Meter for VCV Rack, polyphonic signals and CV hold',
  'meter/start/': 'Meter setup, WAV analysis and live input',
  'meter/developers/': 'Meter development and comparison tests',
};
