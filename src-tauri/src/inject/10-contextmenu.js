  // Context menus for threads and messages: right-clicking opens the 3-dot action menu; a second click keeps the webview menu.
  let activeContextTarget = null;
  let isInvoking = false;
  // Text selected before the right-click keeps the webview's menu (Copy). Not
  // what the click itself selected: WebKit selects the word under a
  // right-click before the menu is asked for, which on macOS kept every
  // message's menu from opening.
  let selectedBeforeRightClick = false;
  document.addEventListener(
    'mousedown',
    (event) => {
      if (event.button === 2 || (event.button === 0 && event.ctrlKey)) selectedBeforeRightClick = Boolean(window.getSelection()?.toString()?.trim());
    },
    { capture: true, passive: true },
  );

  const isContextMenuOpen = () =>
    [...document.querySelectorAll('[role="menu"]:not([data-messdesk-ui="reactions"])')].some(
      (menu) => menu.offsetWidth > 0 || menu.getBoundingClientRect?.().width > 0,
    );

  const dismissContextMenu = () => {
    document.dispatchEvent(new KeyboardEvent('keydown', { key: 'Escape', code: 'Escape', keyCode: 27, which: 27, bubbles: true, cancelable: true }));
  };

  const threadMenuButton = (row) => row.querySelector('[role="button"][aria-haspopup="menu"]');

  const messageMoreButton = (row) => {
    const buttons = [...row.querySelectorAll('[role="toolbar"] [role="button"]')];
    return (
      buttons.find((btn) => {
        if (btn.getAttribute('aria-haspopup') === 'menu') return true;
        const path = btn.querySelector('svg path')?.getAttribute('d') ?? '';
        return /^M456[,\s]410/i.test(path);
      }) ??
      (buttons.length >= 2 ? buttons.at(-1) : null)
    );
  };

  const waitForMessageMoreButton = (row, ms = 200) =>
    new Promise((resolve) => {
      let btn = messageMoreButton(row);
      if (btn) return resolve(btn);
      row.dispatchEvent(new MouseEvent('mouseover', { bubbles: true, cancelable: true, view: window }));
      row.dispatchEvent(new MouseEvent('mouseenter', { bubbles: false, cancelable: true, view: window }));
      const start = Date.now();
      const step = () => {
        btn = messageMoreButton(row);
        if (btn) return resolve(btn);
        if (Date.now() - start >= ms) return resolve(null);
        setTimeout(step, 20);
      };
      setTimeout(step, 20);
    });

  const invokeMenuButton = (btn) => {
    isInvoking = true;
    try {
      btn.click();
    } finally {
      isInvoking = false;
    }
  };

  // Copy Image, in MessDesk's language, puts the picture itself on the clipboard
  // as PNG, which every app pastes. The page fetches it again (the CDN allows
  // that, as for downloads in 19-downloads; an encrypted chat's is a blob:).
  const IMAGE_MENU = 'messdesk-image-menu';
  const imageMenuStyle = document.createElement('style');
  imageMenuStyle.textContent = `
    #${IMAGE_MENU} {
      position: fixed;
      z-index: 2147483000;
      min-width: 160px;
      padding: 6px;
      border-radius: 8px;
      background: var(--card-background, #fff);
      box-shadow: 0 4px 16px rgba(0, 0, 0, 0.2);
      color: var(--primary-text, #050505);
      font: 15px/20px system-ui, -apple-system, sans-serif;
    }
    #${IMAGE_MENU} [role="menuitem"] { padding: 8px 10px; border-radius: 4px; cursor: pointer; outline: none; }
    #${IMAGE_MENU} [role="menuitem"]:is(:hover, :focus-visible) { background: var(--hover-overlay, rgba(0, 0, 0, 0.05)); }
  `;
  withRoot((root) => root.append(imageMenuStyle));
  const closeImageMenu = () => document.getElementById(IMAGE_MENU)?.remove();
  const pngOf = async (src) => {
    const response = await fetch(src, { credentials: 'omit' });
    if (!response.ok) throw new Error(`HTTP ${response.status}`);
    const blob = await response.blob();
    if (blob.type === 'image/png') return blob;
    const bitmap = await createImageBitmap(blob);
    const canvas = document.createElement('canvas');
    canvas.width = bitmap.width;
    canvas.height = bitmap.height;
    canvas.getContext('2d').drawImage(bitmap, 0, 0);
    return new Promise((resolve, reject) => canvas.toBlob((png) => (png ? resolve(png) : reject(new Error('no PNG'))), 'image/png'));
  };
  const openImageMenu = (image, x, y) => {
    const menu = document.createElement('div');
    menu.id = IMAGE_MENU;
    menu.setAttribute('role', 'menu');
    const item = document.createElement('div');
    item.setAttribute('role', 'menuitem');
    item.tabIndex = 0;
    item.textContent = say('Copy Image', 'Sao chép ảnh');
    item.addEventListener('click', () => {
      closeImageMenu();
      activeContextTarget = null;
      // The PNG as a promise, so the write keeps the click's permission.
      navigator.clipboard.write([new ClipboardItem({ 'image/png': pngOf(image.currentSrc || image.src) })]).catch(() => {});
    });
    item.addEventListener('keydown', (event) => {
      if (event.key === 'Enter' || event.key === ' ') {
        event.preventDefault();
        item.click();
      }
    });
    menu.append(item);
    document.body.append(menu);
    menu.style.left = `${Math.max(0, Math.min(x, innerWidth - menu.offsetWidth - 8))}px`;
    menu.style.top = `${Math.max(0, Math.min(y, innerHeight - menu.offsetHeight - 8))}px`;
    item.focus({ preventScroll: true });
  };
  document.addEventListener(
    'mousedown',
    (event) => {
      if (!(event.target instanceof Element) || !event.target.closest(`#${IMAGE_MENU}`)) closeImageMenu();
    },
    { capture: true, passive: true },
  );
  document.addEventListener('keydown', (event) => event.key === 'Escape' && closeImageMenu(), { capture: true, passive: true });
  // Closed without a second right-click: the next one on the picture is a first again.
  const dismissImageMenu = () => {
    if (!document.getElementById(IMAGE_MENU)) return;
    closeImageMenu();
    if (activeContextTarget instanceof HTMLImageElement) activeContextTarget = null;
  };
  window.addEventListener('blur', dismissImageMenu, { passive: true });
  window.addEventListener('wheel', dismissImageMenu, { capture: true, passive: true });

  document.addEventListener(
    'contextmenu',
    (event) => {
      if (!onChatsPage() || document.documentElement.hasAttribute('data-messdesk-resizing')) return;
      if (!(event.target instanceof Element)) return;
      if (event.target.closest('input, textarea, [contenteditable="true"]')) return;
      if (selectedBeforeRightClick) return;

      // 1. Sidebar conversation thread row (#56)
      const threadRow = event.target.closest(`[${LIST_PANE}] [role="row"], [role="navigation"] [role="grid"] [role="row"]`);
      if (threadRow) {
        if (activeContextTarget === threadRow && isContextMenuOpen()) {
          activeContextTarget = null;
          dismissContextMenu();
          return;
        }
        const btn = threadMenuButton(threadRow);
        if (btn) {
          event.preventDefault();
          activeContextTarget = threadRow;
          invokeMenuButton(btn);
          return;
        }
      }

      // 2. A picture in a message: MessDesk's Copy Image (below); a second
      // right-click keeps the webview's menu (Save Image and the rest).
      const image = event.target.closest('[role="main"] :is([data-scope="messages_table"], [data-message-id]) img:not([src*="/images/emoji.php/"])');
      if (image && image.getBoundingClientRect().width > 40) {
        closeImageMenu();
        if (activeContextTarget === image) {
          activeContextTarget = null;
          return;
        }
        event.preventDefault();
        activeContextTarget = image;
        openImageMenu(image, event.clientX, event.clientY);
        return;
      }

      // 3. Chat message bubble (#57). Links, photos and videos keep the
      // webview's menu (Copy Link, Copy Image; see the paste in 10-selection).
      if (event.target.closest('a[href], img, video, svg image')) return;
      const messageRow = event.target.closest('[role="main"] [data-scope="messages_table"], [role="main"] [data-message-id]');
      if (messageRow && !event.target.closest('[data-scope="date_break"], [data-messdesk-ui="composer"], [data-messdesk-ui="chat-header"], [data-messdesk-ui="details"]')) {
        if (activeContextTarget === messageRow && isContextMenuOpen()) {
          activeContextTarget = null;
          dismissContextMenu();
          return;
        }
        event.preventDefault();
        // The word the right-click selected (above).
        window.getSelection()?.removeAllRanges();
        activeContextTarget = messageRow;
        waitForMessageMoreButton(messageRow).then((btn) => {
          if (btn) invokeMenuButton(btn);
          else if (activeContextTarget === messageRow) activeContextTarget = null;
        });
      }
    },
    true,
  );

  document.addEventListener(
    'click',
    (event) => {
      if (!isInvoking && event.isTrusted !== false) activeContextTarget = null;
    },
    { capture: true, passive: true },
  );
  document.addEventListener('keydown', (event) => { if (event.key === 'Escape') activeContextTarget = null; }, { capture: true, passive: true });
  window.addEventListener('popstate', () => { activeContextTarget = null; }, { passive: true });
