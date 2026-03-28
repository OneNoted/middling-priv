import { keyboard } from '$lib/stores/keyboard.svelte';

interface KeyboardNavOptions {
  itemSelector: string;
  activeClass?: string;
}

export function keyboardNav(node: HTMLElement, options: KeyboardNavOptions) {
  let activeIndex = -1;
  const { itemSelector, activeClass = 'bg-surface-2' } = options;
  const cleanups: (() => void)[] = [];

  function getItems(): HTMLElement[] {
    return Array.from(node.querySelectorAll<HTMLElement>(itemSelector));
  }

  function highlight(index: number) {
    const items = getItems();
    // Remove old highlight
    if (activeIndex >= 0 && activeIndex < items.length) {
      items[activeIndex].classList.remove(activeClass);
    }
    activeIndex = index;
    if (activeIndex >= 0 && activeIndex < items.length) {
      items[activeIndex].classList.add(activeClass);
      items[activeIndex].scrollIntoView({ block: 'nearest', behavior: 'smooth' });
    }
  }

  function moveDown(): boolean {
    const items = getItems();
    if (items.length === 0) return false;
    highlight(Math.min(activeIndex + 1, items.length - 1));
    return true;
  }

  function moveUp(): boolean {
    const items = getItems();
    if (items.length === 0) return false;
    highlight(Math.max(activeIndex - 1, 0));
    return true;
  }

  function activate(): boolean {
    const items = getItems();
    if (activeIndex >= 0 && activeIndex < items.length) {
      items[activeIndex].click();
      return true;
    }
    return false;
  }

  cleanups.push(keyboard.register('j', () => moveDown(), 10));
  cleanups.push(keyboard.register('k', () => moveUp(), 10));
  cleanups.push(keyboard.register('Enter', () => activate(), 10));

  return {
    destroy() {
      // Clean up highlight
      const items = getItems();
      if (activeIndex >= 0 && activeIndex < items.length) {
        items[activeIndex].classList.remove(activeClass);
      }
      cleanups.forEach((fn) => fn());
    },
  };
}
