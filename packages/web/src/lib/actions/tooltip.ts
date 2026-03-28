interface TooltipOptions {
  text: string;
  placement?: 'top' | 'bottom';
  delay?: number;
}

export function tooltip(node: HTMLElement, options: TooltipOptions) {
  let { text, placement = 'top', delay = 400 } = options;
  let tipEl: HTMLDivElement | null = null;
  let timer: ReturnType<typeof setTimeout> | null = null;

  function show() {
    timer = setTimeout(() => {
      tipEl = document.createElement('div');
      tipEl.textContent = text;
      tipEl.className = 'tooltip-container';
      document.body.appendChild(tipEl);
      position();
    }, delay);
  }

  function hide() {
    if (timer) {
      clearTimeout(timer);
      timer = null;
    }
    if (tipEl) {
      tipEl.remove();
      tipEl = null;
    }
  }

  function position() {
    if (!tipEl) return;
    const rect = node.getBoundingClientRect();
    const tipRect = tipEl.getBoundingClientRect();

    let top: number;
    if (placement === 'top') {
      top = rect.top - tipRect.height - 6;
    } else {
      top = rect.bottom + 6;
    }
    const left = rect.left + rect.width / 2 - tipRect.width / 2;

    tipEl.style.top = `${Math.max(4, top)}px`;
    tipEl.style.left = `${Math.max(4, left)}px`;
  }

  node.addEventListener('mouseenter', show);
  node.addEventListener('mouseleave', hide);

  return {
    update(newOptions: TooltipOptions) {
      text = newOptions.text;
      placement = newOptions.placement ?? 'top';
      delay = newOptions.delay ?? 400;
    },
    destroy() {
      hide();
      node.removeEventListener('mouseenter', show);
      node.removeEventListener('mouseleave', hide);
    },
  };
}
