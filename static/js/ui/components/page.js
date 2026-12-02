/* Potongan halaman dan tampilan keadaan data. */

import { card, pageHead, statCard, kvItem, emptyState, loadingState, errorCard } from '../bits.js';
import { t } from '../../i18n/index.js';

export { pageHead, statCard, kvItem, emptyState, loadingState, errorCard };

/** Bungkus anak halaman yang belum memakai kartu tanpa menggandakan kartu. */
export function wrapPageCards(page) {
  for (const node of [...page.children]) {
    if (node.classList.contains('page-head') || node.classList.contains('card')) continue;
    if (node.querySelector && node.querySelector('.card')) continue;
    const induk = node.parentNode;
    if (!induk) continue;
    const pembungkus = card(null, null);
    induk.insertBefore(pembungkus, node);
    pembungkus.append(node);
  }
  return page;
}

export function stateBlock(status, {
  emptyTitle = t('common.no_data'),
  emptyHint = '',
  errorTitle = t('ui.load_failed'),
  errorHint = '',
  retry = null,
} = {}) {
  if (status === 'loading') return loadingState();
  if (status === 'error') return errorCard(errorTitle, errorHint, retry);
  if (status === 'empty') return emptyState('list', emptyTitle, emptyHint, retry);
  return null;
}
