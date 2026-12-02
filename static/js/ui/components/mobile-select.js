import { h, icon } from '../../dom.js';
import { modalCard } from '../dialog.js';

function openOptions(select) {
  const title = select.getAttribute('aria-label') || select.labels[0]?.textContent || '';
  const dialog = h('dialog', { class: 'modal option-sheet', 'aria-label': title });
  const list = h('div', { class: 'option-list' });
  const close = () => dialog.close();

  function renderOptions() {
    const rows = [];
    for (const option of select.options) {
      if (option.hidden || option.parentElement.hidden) continue;
      const row = h('button', {
        type: 'button', class: 'option-row', disabled: option.matches(':disabled'),
        'aria-pressed': String(option.selected),
        onclick: () => {
          if (!select.isConnected || option.closest('select') !== select ||
              select.matches(':disabled') || option.matches(':disabled')) { close(); return; }
          const changed = !option.selected;
          select.selectedIndex = option.index;
          close();
          if (changed) {
            select.dispatchEvent(new Event('input', { bubbles: true }));
            select.dispatchEvent(new Event('change', { bubbles: true }));
          }
        },
      }, h('span', { text: option.label }), option.selected ? icon('check') : null);
      rows.push(row);
    }
    list.replaceChildren(...rows);
  }

  dialog.append(modalCard(title, list, null, close));
  const host = select.closest('dialog') || document.body;
  host.append(dialog);
  select.focus({ preventScroll: true });
  renderOptions();
  const observer = new MutationObserver(renderOptions);
  observer.observe(select, { childList: true, subtree: true, attributes: true, characterData: true });
  window.addEventListener('hashchange', close);
  host.addEventListener('close', close);
  dialog.addEventListener('close', () => {
    observer.disconnect();
    window.removeEventListener('hashchange', close);
    host.removeEventListener('close', close);
    dialog.remove();
  }, { once: true });
  dialog.addEventListener('click', (event) => { if (event.target === dialog) close(); });
  list.addEventListener('keydown', (event) => {
    const step = { ArrowDown: 1, ArrowUp: -1 }[event.key];
    if (!step) return;
    event.preventDefault();
    const rows = [...list.querySelectorAll('button:enabled')];
    rows[(rows.indexOf(event.target) + step + rows.length) % rows.length]?.focus();
  });
  dialog.showModal();
  const current = list.querySelector('[aria-pressed="true"]:enabled') || list.querySelector(':enabled');
  current?.focus();
}

export function initMobileSelects() {
  if (typeof HTMLDialogElement === 'undefined' || !HTMLDialogElement.prototype.showModal) return;
  const mobile = window.matchMedia('(max-width: 859px)');
  function isPicker(event) {
    const select = event.target;
    return mobile.matches && select instanceof HTMLSelectElement && !select.matches(':disabled') &&
      !select.hidden && !select.multiple && select.size <= 1;
  }
  // The native menu opens on mousedown. Wait for click so a scroll gesture can finish.
  document.addEventListener('mousedown', (event) => {
    if (event.button === 0 && isPicker(event)) event.preventDefault();
  });
  document.addEventListener('click', (event) => {
    if (!isPicker(event)) return;
    event.preventDefault();
    openOptions(event.target);
  });
  document.addEventListener('keydown', (event) => {
    if (!isPicker(event) || !['Enter', ' ', 'ArrowDown', 'F4'].includes(event.key)) return;
    event.preventDefault();
    openOptions(event.target);
  });
}
