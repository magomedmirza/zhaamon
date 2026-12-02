/* ═══════════════════════════════════════════════════════════════════════════
   pages/about.js — tentang aplikasi ZhaaMon
   ═══════════════════════════════════════════════════════════════════════════ */
import { h, icon, withIcon } from '../dom.js';
import { state } from '../state.js';
import { t } from '../i18n/index.js';
import { card, kvItem, pageHead, pill } from '../ui/bits.js';
import { wrapPageCards } from '../ui/components/page.js';

const FITUR = [
  'nav.short.vouchers-single',
  'nav.users',
  'about.feature.profiles',
  'nav.scheduler',
  'nav.scripts',
];

export function pageAbout() {
  const info = state.info || {};
  const versi = info.version ? 'v' + info.version : '';
  const platform = [info.os, info.arch].filter(Boolean).join(' - ') || t('common.not_available');

  const el = h('section', { class: 'page' });
  el.append(pageHead(t('about.title'), t('about.subtitle')));

  el.append(
    h('section', { class: ['about-hero', 'card'].join(' ') },
      h('img', {
        class: 'about-logo-dark', src: '/logo.png', alt: t('about.logo_alt'),
        width: '112', height: '112',
      }),
      h('img', {
        class: 'about-logo-light', src: '/logo-light.png', alt: t('about.logo_alt'),
        width: '112', height: '112',
      }),
      h('div', { class: 'about-hero-body' },
        h('span', { class: 'about-eyebrow', text: t('about.eyebrow') }),
        h('h2', { class: 'about-title' },
          h('span', { text: 'ZhaaMon' }),
          versi ? pill(versi, 'info') : null),
        h('p', {
          class: 'about-desc',
          text: t('about.description'),
        }),
        h('div', { class: 'about-tags' },
          FITUR.map((key) => h('span', { class: 'about-tag', text: t(key) }))),
        h('div', { class: 'about-actions' },
          h('a', {
            class: 'btn', href: 'https://zhaa.web.id/',
            target: '_blank', rel: 'noopener noreferrer',
          }, withIcon('globe', t('about.open_site'))),
          h('a', {
            class: 'btn ghost', href: 'https://github.com/magomedmirza/zhaamon',
            target: '_blank', rel: 'noopener noreferrer',
          }, withIcon('code', t('about.source_code')))))));

  el.append(h('div', { class: 'about-grid' },
    card(t('about.links_contact'), 'link',
      h('div', { class: 'about-links' },
        link('globe', t('about.website'), 'https://zhaa.web.id/'),
        link('code', t('about.source_code'), 'https://github.com/magomedmirza/zhaamon'),
        link('link', 'LinkedIn', 'https://linkedin.com/in/mirzha99'),
        link('phone', t('about.phone'), 'tel:+6285158331551', '0851-5833-1551'))),
    card(t('about.app_info'), 'info',
      h('dl', { class: 'kv about-info' },
        kvItem(t('about.version'), versi || t('common.not_available')),
        kvItem(t('about.platform'), platform),
        kvItem(t('about.server'), info.name || 'zhaamon-server'),
        kvItem(t('about.mode'), pill(t('shell.lite'), 'info')),
        kvItem(t('about.storage'), t('about.storage_local')),
        kvItem(t('about.interface'), t('about.interface_value'))),
      h('p', {
        class: 'about-note',
        text: t('about.note'),
      }))));

  return wrapPageCards(el);
}

function link(iconName, label, url, text) {
  const external = /^https?:/i.test(url);
  return h('a', {
    class: 'about-link',
    href: url,
    ...(external ? { target: '_blank', rel: 'noopener noreferrer' } : {}),
  },
    h('span', { class: 'about-link-icon' }, icon(iconName)),
    h('span', { class: 'about-link-text' },
      h('strong', { text: label }),
      h('small', { text: text || url.replace(/^https?:\/\//, '') })),
    icon('chevron-right', 'about-link-arrow'));
}
