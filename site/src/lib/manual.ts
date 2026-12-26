import { product } from './products';
import { readFileSync } from 'node:fs';

export type Entry = {
  name: string;
  plugin: string;
  category: string;
  id: string;
  module: string;
  slug: string;
  base: string;
  parent: string | null;
  mono: boolean;
  recommended: boolean;
  basic: boolean;
  latest: boolean;
  console: boolean;
  compatible: boolean;
  article: string;
  summary: string;
  params: {
    name: string;
    display: string;
    unit: string;
    separator: string;
    min: string;
    max: string;
    setup: boolean;
    options: string[];
  }[];
  latency: { rate: number; samples: number }[];
  setupLatency: { option: string; samples: number }[];
  post?: { url: string; title: string };
  guide: string;
  signalPath: string;
  auStart?: string;
  auSubtype: number;
  auv3Subtype: number;
  changes: string[];
};

export const { repo, url } = product('suite');
export const page = (effect: Entry, consolidated = false) =>
  url('plugins/' + effect.slug + '/' + (consolidated ? '?product=consolidated' : ''));
export const effects: Entry[] = JSON.parse(readFileSync('.cache/catalog.json', 'utf8'));
const byName = new Map(effects.map((e) => [e.plugin, e]));
export const mention = (name: string) => byName.get(name);
export const categories = [...new Set(effects.map((e) => e.category))].sort((a, b) =>
  a.localeCompare(b)
);
export function moreLike(effect: Entry) {
  const sameFamily = (e: Entry) =>
    e.base === effect.base ||
    (effect.post && e.post?.url === effect.post.url) ||
    e.name.replace(/\d+$/, '') === effect.name.replace(/\d+$/, '');
  return effects.filter((e) => e.slug !== effect.slug && sameFamily(e));
}
